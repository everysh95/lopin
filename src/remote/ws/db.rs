use std::{fmt::Display, net::SocketAddr, sync::Arc};

use axum::{
    extract::{
        ws::{Message, WebSocket},
        Path, State, WebSocketUpgrade,
    },
    routing::{any, delete, get, post, put},
    Json, Router,
};
use futures_util::{SinkExt, TryStreamExt};
use reqwest::ClientBuilder;
use reqwest_websocket::Upgrade;
use serde::{Deserialize, Serialize};
use serde_json::to_string;
use tokio::{
    net::TcpListener, sync::{RwLock, broadcast::Sender, oneshot}, task::JoinHandle,
};

use crate::{
    DBResult, DataBase, DataBaseLike, IDList, IDListLike, Store, StoreLike, Table, TableAnyValue, TableResult, database, db_error, store, wrap_result, wrap_result_debug,
};

#[derive(Debug,Clone)]
pub struct WSDataBase {
    db: DataBase,
    link_start_job: Arc<RwLock<Option<JoinHandle<()>>>>,
    link_jobs: Arc<RwLock<Vec<JoinHandle<DBResult>>>>,
    ws_jobs: Arc<RwLock<Vec<JoinHandle<DBResult>>>>,
    ws_sender: Sender<Command>,
    rec_sender: Sender<Command>,
}

pub fn ws_database() -> WSDataBase {
    let (ws_sender, _) = tokio::sync::broadcast::channel::<Command>(5);
    let (rec_sender, _) = tokio::sync::broadcast::channel::<Command>(5);
    WSDataBase {
        db: database(),
        link_jobs: Arc::new(RwLock::new(vec![])),
        ws_jobs: Arc::new(RwLock::new(vec![])),
        link_start_job: Arc::new(RwLock::new(None)),
        ws_sender,
        rec_sender
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
enum Command {
    Init,
    Close,
    CreateTable(Table),
    DeleteTable(String),
    Insert((String, Store<Store<TableAnyValue>>)),
    Update((String, Store<Store<Option<TableAnyValue>>>)),
    Delete((String, usize)),
}

impl Command {
    fn is_close(&self) -> bool {
        match self {
            Command::Close => true,
            _ => false,
        }
    }
}

fn wrap_result_hander(result: DBResult) {
    match result {
        Ok(_) => {}
        Err(err) => {
            println!("error: {}", err.get_msg())
        }
    }
}

async fn init_handler(State(state): State<WSDataBase>) -> Json<Store<Table>> {
    let mut tables = store();
    for table_name in state.db.get_names().await {
        let table = state.select(&table_name).await.ok();
        tables |= table;
    }
    Json(tables)
}

async fn link_handler(
    socket_upgrade: WebSocketUpgrade,
    State(state): State<WSDataBase>,
) -> axum::http::Response<axum::body::Body> {
    socket_upgrade.on_upgrade(async move |socket| {
        state.add_socket(socket).await;
    })
}

async fn ct_hander(State(state): State<WSDataBase>, Json(table): Json<Table>) {
    wrap_result_hander(state.create_table(table).await);
}
async fn dt_hander(State(state): State<WSDataBase>, Path(table_name): Path<String>) {
    wrap_result_hander(state.delete_table(&table_name).await);
}
async fn insert_hander(
    State(state): State<WSDataBase>,
    Path(table_name): Path<String>,
    Json(values): Json<Store<Store<TableAnyValue>>>,
) {
    wrap_result_hander(state.insert(&table_name, values).await);
}
async fn update_hander(
    State(state): State<WSDataBase>,
    Path(table_name): Path<String>,
    Json(values): Json<Store<Store<Option<TableAnyValue>>>>,
) {
    wrap_result_hander(state.update(&table_name, values).await);
}
async fn delete_hander(
    State(state): State<WSDataBase>,
    Path((table_name,id)): Path<(String,usize)>,
) {
    let s = store() | (id, ());
    wrap_result_hander(state.dalete(&table_name, s.clone() & s).await);
}

impl WSDataBase {
    pub async fn dummy_link(&self) {
        {
            let ldb = self.clone();
            let (task_s, task_r) = oneshot::channel::<()>();
            let job = tokio::spawn(async move {
                let mut ws_receiver = ldb.ws_sender.subscribe();
                wrap_result_debug(task_s.send(()))?;
                loop {
                    let com = wrap_result(ws_receiver.recv().await)?;
                    if com.is_close() {
                        return Ok(());
                    }
                    wrap_result(ldb.recieve_ws(com).await)?;
                }
            });
            task_r.await.unwrap();
            {
                let mut jobs = self.link_jobs.write().await;
                jobs.push(job);
            }
        }
    }
    pub async fn add_link(&self, link_origin: &str) -> DBResult {
        {
            {
                let ldb = self.clone();
                let origin = link_origin.to_string();
                let (task_s, task_r) = oneshot::channel::<()>();
                let job = tokio::spawn(async move {
                    let mut ws_receiver = ldb.ws_sender.subscribe();
                    wrap_result_debug(task_s.send(()))?;
                    loop {
                        let com = wrap_result(ws_receiver.recv().await)?;
                        if com.is_close() {
                            return Ok(());
                        }
                        ldb.send_link(&origin.clone(), &com).await?;
                    }
                });
                wrap_result(task_r.await)?;
                {
                    let mut jobs = self.link_jobs.write().await;
                    jobs.push(job);
                }
            }

            let ws_origin = link_origin.replacen("http", "ws", 1);
            {
                let ldb = self.clone();
                let client = wrap_result(ClientBuilder::new().build())?;
                let resp = wrap_result(
                    client
                        .get(&format!("{}/link", &ws_origin))
                        .upgrade()
                        .send()
                        .await,
                )?;
                let mut ws = wrap_result(resp.into_websocket().await)?;
                let (task_s, task_r) = oneshot::channel::<()>();
                let job = tokio::spawn(async move {
                    wrap_result_debug(task_s.send(()))?;
                    while let Some(msg) = wrap_result(ws.try_next().await)? {
                        match msg {
                            reqwest_websocket::Message::Text(text) => {
                                let com = wrap_result(serde_json::from_str::<Command>(&text))?;
                                ldb.recieve_ws(com).await?;
                            }
                            reqwest_websocket::Message::Close { code: _, reason: _ } => {
                                return Ok(());
                            }
                            _ => {}
                        }
                    }
                    Ok(())
                });
                wrap_result(task_r.await)?;
                {
                    let mut jobs = self.ws_jobs.write().await;
                    jobs.push(job);
                }
            }
            Ok(())
        }
    }
    pub async fn init(&self, link_origin: &str) -> DBResult {
        self.add_link(link_origin).await?;
        self.send_link(link_origin, &Command::Init).await?;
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
            .route("/link", any(link_handler))
            .route("/init", get(init_handler))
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
        self.dummy_link().await;
        Ok(())
    }
    pub async fn link_wait(&self) -> DBResult {
        {
            let mut rlsj = self.link_start_job.write().await;
            if let Some(lsj) = rlsj.as_mut() {
                let _ = lsj.await;
            }
        }
        let mut jobs = self.link_jobs.write().await;
        let mut errors = vec![];
        for job in jobs.iter_mut() {
            if let Err(err) = wrap_result(job.await) {
                errors.push(err.get_msg());
            }
        }
        if errors.len() > 0 {
            return db_error(errors.join("\n"));
        }
        Ok(())
    }
    pub async fn link_stop(&self) -> DBResult {
        {
            let mut rlsj = self.link_start_job.write().await;
            if let Some(lsj) = rlsj.as_mut() {
                let _ = lsj.abort();
            }
            *rlsj = None;
        }
        self.send_links_no_wait(&Command::Close).await?;
        let mut errors = vec![];
        {
            let mut jobs = self.link_jobs.write().await;
            for job in jobs.iter_mut() {
                if let Err(err) = wrap_result(job.await) {
                    errors.push(err.get_msg());
                }
            }
        }
        {
            let jobs = self.ws_jobs.write().await;
            for job in jobs.iter() {
                job.abort();
            }
        }
        if errors.len() > 0 {
            return db_error(errors.join("\n"));
        }
        Ok(())
    }
    async fn add_socket(&self, mut ws: WebSocket) {
        let ldb = self.clone();
        let job = tokio::spawn(async move {
            let mut ws_receiver = ldb.ws_sender.subscribe();
            loop {
                let com = wrap_result(ws_receiver.recv().await)?;
                if com.is_close() {
                    wrap_result(ws.close().await)?;
                    return Ok(());
                }
                let text = wrap_result(serde_json::to_string(&com))?;
                wrap_result(ws.send(Message::Text(text.into())).await)?;
            }
        });
        {
            let mut jobs = self.link_jobs.write().await;
            jobs.push(job);
        }
    }
    async fn recieve_ws(&self, com: Command) -> DBResult {
        match com.clone() {
            Command::Update((t, d)) => {
                self.db.update(&t, d).await?;
            }
            Command::DeleteTable(t) => {
                self.db.delete_table(&t).await?;
            }
            Command::Delete((t, d)) => {
                let s = store() | (d,());
                self.db.dalete(&t, s.clone() & s).await?;
            }
            Command::Init => {
                // no operation
            }
            Command::Close => {
                // no operation
            }
            Command::CreateTable(d) => {
                self.db.create_table(d).await?;
            }
            Command::Insert((t, d)) => {
                self.db.insert(&t, d).await?;
            }
        }
        if self.rec_sender.receiver_count() > 0 {
            wrap_result_debug(self.rec_sender.send(com.clone()))?;
        }
        Ok(())
    }
    async fn send_links(&self, com: &Command) -> DBResult {
        let waiter = self.wait_command(com);
        let _ = wrap_result(self.ws_sender.send(com.clone()))?;
        (wrap_result(waiter.await)?)?;
        Ok(())
    }
    async fn send_links_no_wait(&self, com: &Command) -> DBResult {
        let _ = wrap_result(self.ws_sender.send(com.clone()))?;
        Ok(())
    }
    fn wait_command(&self,com:&Command) -> JoinHandle<DBResult> {
        let com = com.clone();
        let mut rec = self.rec_sender.subscribe();
        let job = tokio::spawn(async move {
            let com_text = wrap_result(to_string(&com))?;
            let mut rcom = wrap_result(rec.recv().await)?;
            let mut rcom_text = wrap_result(to_string(&rcom))?;
            while com_text != rcom_text {
                rcom = wrap_result(rec.recv().await)?;
                if rcom.is_close() {
                    return db_error(format!("after closed send command:{:?}",&com));
                }
                rcom_text = wrap_result(to_string(&rcom))?;
            }
            Ok(())
        });
        job
    }
    async fn send_link(&self, origin: &str, com: &Command) -> DBResult {
        let client = wrap_result(ClientBuilder::new().build())?;
        match com {
            Command::Close => {
                // no operation
            }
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
            Command::Init => {
                let resp = wrap_result(client.get(format!("{}/init", origin)).send().await)?;
                let tables = wrap_result(resp.json::<Store<Table>>().await)?;
                for table in tables.get_values() {
                    self.create_table(table).await?;
                }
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
        Ok(())
    }
}

impl DataBaseLike for WSDataBase {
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
    async fn select(&self,table_name: &str) -> TableResult{
        self.db.select(table_name).await
    }
    async fn select_tmp(&self) -> TableResult {
        self.db.select_tmp().await
    }
    async fn insert(&self, table_name: &str, values: Store<Store<TableAnyValue>>) -> DBResult {
        let com = Command::Insert((table_name.to_string(), values.clone()));
        // self.db.insert(table_name, values).await?;
        self.send_links(&com).await?;
        Ok(())
    }
    async fn update(&self, table_name: &str, values: Store<Store<Option<TableAnyValue>>>) -> DBResult {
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

impl Display for WSDataBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.db))?;
        Ok(())
    }
}
