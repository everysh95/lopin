use std::{fmt::Display, net::SocketAddr, sync::Arc};

use axum::{Json, Router, extract::{Path, State, }, routing::{delete, post, put}};
use reqwest::ClientBuilder;
use serde::{Deserialize, Serialize};
use tokio::{
    net::
        TcpListener
    ,
    sync::RwLock,
    task::JoinHandle,
};

use crate::{
    DataBase, DataBaseLike, IDList, IDListLike, Store, Table, TableAnyValue, database, store,
};

#[derive(Debug, Clone)]
pub struct HttpDataBase {
    db: DataBase,
    link_target: Arc<RwLock<Vec<String>>>,
    link_start_job: Arc<RwLock<Option<JoinHandle<()>>>>,
    accsess_addr: String
}

pub fn http_database(addr: &str) -> HttpDataBase {
    HttpDataBase {
        db: database(),
        link_target: Arc::new(RwLock::new(vec![])),
        link_start_job: Arc::new(RwLock::new(None)),
        accsess_addr: addr.to_string()
    }
}

#[derive(Debug, Serialize, Deserialize)]
enum Command {
    Link(String),
    Init(String),
    CreateTable(Table),
    DeleteTable(String),
    Insert((String, Store<Store<TableAnyValue>>)),
    Update((String, Store<Store<TableAnyValue>>)),
    Delete((String, IDList)),
}

async fn init_handler(State(state): State<HttpDataBase>,link_origin: String) {
    {
        let mut targets = state.link_target.write().await;
        targets.push(link_origin.clone());
    }
    for table_name in state.db.get_names().await {
        let table = state.select_table(&table_name).await;
        state.send_link(&link_origin, &Command::CreateTable(table)).await;
    }
}

async fn link_handler(State(state): State<HttpDataBase>,link_origin: String) {
    let mut targets = state.link_target.write().await;
    targets.push(link_origin.clone());
}

async fn ct_hander(State(state): State<HttpDataBase>, Json(table): Json<Table>) {
    state.db.create_table(table).await;
}
async fn dt_hander(State(state): State<HttpDataBase>, Path(table_name): Path<String>) {
    state.db.delete_table(&table_name).await;
}
async fn insert_hander(State(state): State<HttpDataBase>, Path(table_name): Path<String>, Json(values): Json<Store<Store<TableAnyValue>>>) {
    state.db.insert(&table_name, values).await;
}
async fn update_hander(State(state): State<HttpDataBase>, Path(table_name): Path<String>, Json(values): Json<Store<Store<TableAnyValue>>>) {
    state.db.update(&table_name, values).await;
}
async fn delete_hander(State(state): State<HttpDataBase>, Path(table_name): Path<String>, Path(id): Path<usize>) {
    let s = store() | (id,());
    state.db.dalete(&table_name, s.clone() & s).await;
}

impl HttpDataBase {
    pub async fn add_link(&self, link_origin: &str) {
    {
        self.send_link(link_origin, &Command::Link(self.accsess_addr.clone())).await;
        let mut targets = self.link_target.write().await;
        targets.push(link_origin.to_string());
    }

    }
    pub async fn init(&self, link_origin: &str) {
        self.send_link(link_origin, &Command::Init(self.accsess_addr.clone())).await;
        let mut targets = self.link_target.write().await;
        targets.push(link_origin.to_string());
    }
    pub async fn link_start(&self, lisen_addr: &str) {
        {
            let rlsj = self.link_start_job.read().await;
            if let Some(lsj) = rlsj.as_ref() {
                lsj.abort();
            }
        }
        let laddr = lisen_addr.to_string();
        let listener = TcpListener::bind(&laddr).await.unwrap();
        let app_router = Router::new()
        .route("/link", post(link_handler))
        .route("/init", post(init_handler))
        .route("/table", post(ct_hander))
        .route("/table/{table_name}", delete(dt_hander))
        .route("/table/{table_name}/data", post(insert_hander))
        .route("/table/{table_name}/data", put(update_hander))
        .route("/table/{table_name}/data/{id}", delete(delete_hander))
        .with_state(self.clone());
        let job = tokio::spawn(async move {
            let _ = axum::serve(listener, app_router.into_make_service_with_connect_info::<SocketAddr>()).await;
        });
        {
            let mut rlsj = self.link_start_job.write().await;
            *rlsj = Some(job);
        }
    }
    pub async fn link_wait(&self) {
        {
            let mut rlsj = self.link_start_job.write().await;
            if let Some(lsj) = rlsj.as_mut() {
                let _ = lsj.await;
            }
        }
    }
    pub async fn link_stop(&self) {
        {
            let mut rlsj = self.link_start_job.write().await;
            if let Some(lsj) = rlsj.as_mut() {
                let _ = lsj.abort();
            }
        }
    }
    async fn send_links(&self, com: &Command) {
        let link_target = self.link_target.read().await;
        for t in link_target.clone() {
            self.send_link(&t,com).await;
        }
    }
    async fn send_link(&self, origin: &str, com: &Command) {
        match ClientBuilder::new().build() {
            Err(err) => {println!("error:{:?}",err)}
            Ok(client) => match com {
                Command::Update((t,d)) => {
                    match client.put(format!("{}/table/{}/data",origin,t)).json(d).send().await {
                        Ok(_) => {},
                        Err(err) => {println!("error:{:?}",err);}
                    };
                }
                Command::DeleteTable(t) => {
                    match client.delete(format!("{}/table/{}",origin,t)).send().await {
                        Ok(_) => {},
                        Err(err) => {println!("error:{:?}",err);}
                    }
                },
                Command::Delete((t,d)) => {
                    for id in d.get_ids() {
                        match client.delete(format!("{}/table/{}/data/{}",origin,t,id)).send().await {
                            Ok(_) => {},
                            Err(err) => {println!("error:{:?}",err);}
                        }
                    }
                },
                Command::Link(d) => {
                    let d = d.clone();
                    match client.post(format!("{}/link",origin)).body(d).send().await {
                        Ok(_) => {},
                        Err(err) => {println!("error:{:?}",err);}
                    }
                },
                Command::Init(d) => {
                    let d = d.clone();
                    match client.post(format!("{}/init",origin)).body(d).send().await {
                        Ok(_) => {},
                        Err(err) => {println!("error:{:?}",err);}
                    }
                },
                Command::CreateTable(d) => {
                    match client.post(format!("{}/table",origin)).json(d).send().await {
                        Ok(_) => {},
                        Err(err) => {println!("error:{:?}",err);}
                    }
                },
                Command::Insert((t,d)) => {
                    match client.post(format!("{}/table/{}/data",origin,t)).json(d).send().await {
                        Ok(_) => {},
                        Err(err) => {println!("error:{:?}",err);}
                    }
                },
            }
        }
    }
}

impl DataBaseLike for HttpDataBase {
    async fn get_names(&self) -> Vec<String> {
        self.db.get_names().await
    }
    async fn create_table(&self, table: Table) {
        let com = Command::CreateTable(table.clone());
        self.db.create_table(table).await;
        self.send_links(&com).await;
    }
    async fn delete_table(&self, table_name: &str) {
        let com = Command::DeleteTable(table_name.to_string());
        self.db.delete_table(table_name).await;
        self.send_links(&com).await;
    }
    async fn select(&self, table_name: &str) -> Store<Store<TableAnyValue>> {
        self.db.select(table_name).await
    }
    async fn select_table(&self, table_name: &str) -> Table {
        self.db.select_table(table_name).await
    }
    async fn insert(&self, table_name: &str, values: Store<Store<TableAnyValue>>) {
        let com = Command::Insert((table_name.to_string(), values.clone()));
        self.db.insert(table_name, values).await;
        self.send_links(&com).await;
    }
    async fn update(&self, table_name: &str, values: Store<Store<TableAnyValue>>) {
        let com = Command::Update((table_name.to_string(), values.clone()));
        self.db.update(table_name, values).await;
        self.send_links(&com).await;
    }
    async fn dalete(&self, table_name: &str, ids: IDList) {
        let com = Command::Delete((table_name.to_string(), ids.clone()));
        self.db.dalete(table_name, ids).await;
        self.send_links(&com).await;
    }
}

impl Display for HttpDataBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.db))?;
        Ok(())
    }
}
