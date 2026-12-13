use std::{fmt::Display, net::SocketAddr, sync::Arc};

use axum::{
    extract::{
        Path, State,
    },
    routing::{delete, post, put},
    Json, Router,
};
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use base64::Engine;
use getrandom::rand_core::TryRng;
use reqwest::{ClientBuilder, StatusCode};
use serde::{Deserialize, Serialize};
use tokio::{
    net::TcpListener,
    sync::RwLock,
    task::JoinHandle,
};

use crate::{
    DBResult, DataBase, DataBaseLike, IDList, IDListLike, Store, StoreLike, Table, TableAnyValue, TableResult, create_db_error, database, op_set, op_where, store, wrap_result,
};

#[derive(Debug, Clone)]
pub struct HttpDataBase {
    db: DataBase,
    link_start_job: Arc<RwLock<Option<JoinHandle<()>>>>,
    queue_store: Arc<RwLock<Store<Vec<Command>>>>,
    token_store: Arc<RwLock<Store<String>>>,
    remote_url: Arc<RwLock<Option<String>>>,
    remote_token: Arc<RwLock<Option<String>>>,
}

pub fn http_database() -> HttpDataBase {
    HttpDataBase {
        db: database(),
        link_start_job: Arc::new(RwLock::new(None)),
        queue_store: Arc::new(RwLock::new(store())),
        token_store: Arc::new(RwLock::new(store())),
        remote_url: Arc::new(RwLock::new(None)),
        remote_token: Arc::new(RwLock::new(None)),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
enum Command {
    Sync,
    CreateTable(Table),
    DeleteTable(String),
    Insert((String, Store<Store<TableAnyValue>>)),
    Update((String, Store<Store<Option<TableAnyValue>>>)),
    Delete((String, usize)),
}

fn wrap_result_hander(result: DBResult) {
    match result {
        Ok(_) => {}
        Err(err) => {
            println!("error: {}", err.get_msg())
        }
    }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
struct InitResult {
    token: String,
    data: Store<Table>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct InitReq {
    old_token: Option<String>,
}


fn get_token() -> Result<String,StatusCode> {
    let mut key = [0u8; 32];
    match getrandom::SysRng.try_fill_bytes(&mut key) {
        Ok(()) => {
            let key : Vec<_> = key.iter().cloned().collect();
            let token = base64::engine::general_purpose::URL_SAFE.encode(key);
            Ok(token)
        }
        Err(_) => {
            Err(StatusCode::BAD_REQUEST)
        }
    }
}

async fn init_handler(
    State(state): State<HttpDataBase>,
    Json(init_req): Json<InitReq>,
) -> Result<Json<InitResult>,StatusCode> {
    let mut tables = store();
    let token = get_token()?;
    match init_req.old_token {
        Some(old) => {
            {
                let mut token_store = state.token_store.write().await;
                *token_store = token_store.clone() & op_where(|t| t == old.clone()) & token_store.clone() << op_set(|_| token.clone());
            }
        }
        None => {
            for table_name in state.db.get_names().await {
                let table = state.select(&table_name).await.ok();
                tables |= table;
            }
            {
                let mut token_store = state.token_store.write().await;
                let mut queue_store = state.queue_store.write().await;
                *token_store |= Some(token.clone());
                let id = token_store.get_max_id();
                queue_store.insert(id, vec![]);
            }
        }
    }
    Ok(Json(InitResult { token, data: tables }))
}

async fn auth_handle(
    state: &HttpDataBase,
    auth: Option<TypedHeader<Authorization<Bearer>>>,
) -> Result<usize,StatusCode>
{

    let auth = auth.ok_or(StatusCode::UNAUTHORIZED)?;
    let token = auth.token();
    let ts = state.token_store.read().await.clone();
    let tids = ts & op_where(|n| n == token.to_string());
    match tids.get_ids().first() {
        None => Err(StatusCode::UNAUTHORIZED),
        Some(&id) => {
            Ok(id)
        }
    }
}

async fn queue_handler(
    State(state): State<HttpDataBase>,
    auth: Option<TypedHeader<Authorization<Bearer>>>,
) -> Result<Json<Vec<Command>>,StatusCode> {
    let id = auth_handle(&state,auth).await?;
    {
        let mut rqueue = state.queue_store.write().await;
        let res = rqueue.select(id).unwrap_or(vec![]);
        rqueue.update(id,vec![]);
        Ok(Json(res))
    }
}

async fn ct_hander(
    State(state): State<HttpDataBase>,
    auth: Option<TypedHeader<Authorization<Bearer>>>,
    Json(table): Json<Table>,
) -> Result<(),StatusCode> {
    let _id = auth_handle(&state,auth).await?;
    wrap_result_hander(state.create_table(table).await);
    Ok(())
}
async fn dt_hander(
    State(state): State<HttpDataBase>,
    auth: Option<TypedHeader<Authorization<Bearer>>>,
    Path(table_name): Path<String>,
) -> Result<(),StatusCode> {
    let _id = auth_handle(&state,auth).await?;
    wrap_result_hander(state.delete_table(&table_name).await);
    Ok(())
}
async fn insert_hander(
    State(state): State<HttpDataBase>,
    Path(table_name): Path<String>,
    auth: Option<TypedHeader<Authorization<Bearer>>>,
    Json(values): Json<Store<Store<TableAnyValue>>>,
) -> Result<(),StatusCode> {
    let _id = auth_handle(&state,auth).await?;
    wrap_result_hander(state.insert(&table_name, values).await);
    Ok(())
}
async fn update_hander(
    State(state): State<HttpDataBase>,
    Path(table_name): Path<String>,
    auth: Option<TypedHeader<Authorization<Bearer>>>,
    Json(values): Json<Store<Store<Option<TableAnyValue>>>>,
) -> Result<(),StatusCode> {
    let _id = auth_handle(&state,auth).await?;
    wrap_result_hander(state.update(&table_name, values).await);
    Ok(())
}
async fn delete_hander(
    State(state): State<HttpDataBase>,
    auth: Option<TypedHeader<Authorization<Bearer>>>,
    Path((table_name, id)): Path<(String, usize)>,
) -> Result<(),StatusCode> {
    let _id = auth_handle(&state,auth).await?;
    let s = store() | (id, ());
    wrap_result_hander(state.dalete(&table_name, s.clone() & s).await);
    Ok(())
}

impl HttpDataBase {
    pub async fn init(&self, link_origin: &str) -> DBResult {
        let client = wrap_result(ClientBuilder::new().build())?;
        let init_req = InitReq {old_token: None};
        let resp = wrap_result(client.post(format!("{}/init", link_origin)).json(&init_req).send().await)?;
        let initr = wrap_result(resp.json::<InitResult>().await)?;
        let token = initr.token;
        {
            let mut remote_url = self.remote_url.write().await;
            let mut remote_token = self.remote_token.write().await;
            *remote_url = Some(link_origin.to_string());
            *remote_token = Some(token);
        }
        for table in initr.data.get_values() {
            self.db.create_table(table).await?;
        }
        Ok(())
    }
    pub async fn link_start(&self, lisen_addr: &str) -> DBResult {
        {
            let rlsj = self.link_start_job.read().await;
            if let Some(lsj) = rlsj.as_ref() {
                lsj.abort();
            }
        }
        let laddr = lisen_addr.to_string();
        let listener = wrap_result(TcpListener::bind(&laddr).await)?;
        let app_router = Router::new()
            .route("/init", post(init_handler))
            .route("/queue", delete(queue_handler))
            .route("/table", post(ct_hander))
            .route("/table/{table_name}", delete(dt_hander))
            .route("/table/{table_name}/data", post(insert_hander))
            .route("/table/{table_name}/data", put(update_hander))
            .route("/table/{table_name}/data/{id}", delete(delete_hander))
            .with_state(self.clone());
        let job = tokio::spawn(async move {
            let _ = axum::serve(
                listener,
                app_router.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
        });
        {
            let mut rlsj = self.link_start_job.write().await;
            *rlsj = Some(job);
        }
        Ok(())
    }
    pub async fn sync(&self) -> DBResult {
        self.send_links(&Command::Sync).await?;
        Ok(())
    }
    async fn recieve_ws(&self, com: Command) -> DBResult {
        match com.clone() {
            Command::Sync => {}
            Command::Update((t, d)) => {
                self.db.update(&t, d).await?;
            }
            Command::DeleteTable(t) => {
                self.db.delete_table(&t).await?;
            }
            Command::Delete((t, d)) => {
                let s = store() | (d, ());
                self.db.dalete(&t, s.clone() & s).await?;
            }
            Command::CreateTable(d) => {
                self.db.create_table(d).await?;
            }
            Command::Insert((t, d)) => {
                self.db.insert(&t, d).await?;
            }
        }
        Ok(())
    }
    async fn send_links(&self, com: &Command) -> DBResult {
        match self.remote_url.read().await.clone() {
            Some(origin) => {
                self.send_link(&origin, com).await?;
            }
            None => {
                self.recieve_ws(com.clone()).await?;
            }
        }
        match com {
            Command::Sync => {return Ok(());}
            _ => {}
        }
        if self.link_start_job.read().await.is_some() {
            let mut queue_store = self.queue_store.write().await;
            for id in queue_store.get_ids() {
                let mut q = queue_store.select(id).unwrap();
                q.push(com.clone());
                queue_store.update(id, q);
            }
        }
        Ok(())
    }
    async fn send_link(&self, origin: &str, com: &Command) -> DBResult {
        let mut headers = reqwest::header::HeaderMap::new();
        {
            let token = self.remote_token.read().await.clone().ok_or(create_db_error("no auth".to_string()))?;
            headers.insert(reqwest::header::AUTHORIZATION, wrap_result(format!("Bearer {}",token).parse())?);
        }
        let client = wrap_result(ClientBuilder::new().default_headers(headers).build())?;
        match com {
            Command::Sync => {}
            Command::Update((t, d)) => {
                wrap_result(
                    client
                        .put(format!("{}/table/{}/data", origin, t))
                        .json(d)
                        .send()
                        .await,
                )?;
            }
            Command::DeleteTable(t) => {
                wrap_result(
                    client
                        .delete(format!("{}/table/{}", origin, t))
                        .send()
                        .await,
                )?;
            }
            Command::Delete((t, d)) => {
                wrap_result(
                    client
                        .delete(format!("{}/table/{}/data/{}", origin, t, d.clone()))
                        .send()
                        .await,
                )?;
            }
            Command::CreateTable(d) => {
                wrap_result(
                    client
                        .post(format!("{}/table", origin))
                        .json(d)
                        .send()
                        .await,
                )?;
            }
            Command::Insert((t, d)) => {
                wrap_result(
                    client
                        .post(format!("{}/table/{}/data", origin, t))
                        .json(d)
                        .send()
                        .await,
                )?;
            }
        }
        {
            let resp = wrap_result(client.delete(format!("{}/queue", origin)).send().await)?;
            let qcoms = wrap_result(resp.json::<Vec<Command>>().await)?;
            for qcom in qcoms {
                wrap_result(self.recieve_ws(qcom).await)?;
            }
        }
        Ok(())
    }
}

impl DataBaseLike for HttpDataBase {
    async fn get_names(&self) -> Vec<String> {
        self.db.get_names().await
    }
    async fn create_table(&self, table: Table) -> DBResult {
        let com = Command::CreateTable(table.clone());
        // self.db.create_table(table).await?;
        self.send_links(&com).await?;
        Ok(())
    }
    async fn delete_table(&self, table_name: &str) -> DBResult {
        let com = Command::DeleteTable(table_name.to_string());
        // self.db.delete_table(table_name).await?;
        self.send_links(&com).await?;
        Ok(())
    }
    async fn select(&self, table_name: &str) -> TableResult {
        self.send_links(&Command::Sync).await?;
        self.db.select(table_name).await
    }
    async fn select_tmp(&self) -> TableResult {
        self.send_links(&Command::Sync).await?;
        self.db.select_tmp().await 
    }
    async fn insert(&self, table_name: &str, values: Store<Store<TableAnyValue>>) -> DBResult {
        let com = Command::Insert((table_name.to_string(), values.clone()));
        // self.db.insert(table_name, values).await?;
        self.send_links(&com).await?;
        Ok(())
    }
    async fn update(
        &self,
        table_name: &str,
        values: Store<Store<Option<TableAnyValue>>>,
    ) -> DBResult {
        let com = Command::Update((table_name.to_string(), values.clone()));
        // self.db.update(table_name, values).await?;
        self.send_links(&com).await?;
        Ok(())
    }
    async fn dalete(&self, table_name: &str, ids: IDList) -> DBResult {
        // self.db.dalete(table_name, ids).await?;
        for id in ids.get_ids() {
            let com = Command::Delete((table_name.to_string(), id.clone()));
            self.send_links(&com).await?;
        }
        Ok(())
    }
}

impl Display for HttpDataBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.db))?;
        Ok(())
    }
}
