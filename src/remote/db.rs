
use std::{fmt::Display, sync::Arc};

use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_vec};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}, sync::RwLock, task::JoinHandle,
};

use crate::{DataBase, IDList, IDListLike, Store, StoreLike, Table, TableAnyValue, database, table};

#[derive(Debug, Clone)]
pub struct RemoteDataBase {
    db: Arc<RwLock<DataBase>>,
    link_target: Arc<RwLock<Vec<String>>>,
}

pub fn remote_database() -> RemoteDataBase {
    RemoteDataBase {
        db: Arc::new(RwLock::new(database())),
        link_target: Arc::new(RwLock::new(vec![]))
    }
}

#[derive(Debug, Serialize, Deserialize)]
enum Command {
    Init,
    CreateTable(Table),
    DeleteTable(String),
    Insert((String, Store<Store<TableAnyValue>>)),
    Update((String, Store<Store<TableAnyValue>>)),
    Delete((String, IDList)),
}


impl RemoteDataBase {
    pub async  fn add_link(&self,addr: &str) {
        let mut link_target = self.link_target.write().await;
        link_target.push(addr.to_string());
    }
    pub async fn link_start(&self,lisen_addr: &str) -> JoinHandle<()>{
        let ldb = self.clone();
        let laddr = lisen_addr.to_string();
        let lisener = TcpListener::bind(&laddr).await.unwrap();
        let r = tokio::spawn(async move {
            loop {
                let (mut socket, _) = lisener.accept().await.unwrap();
                ldb.receive(&mut socket).await;
                let _ = socket.write_u16(1).await;
                let _ = socket.shutdown().await.unwrap();
            }
        });
        r
    }
    pub async fn init(&self) {
        self.send_links(Command::Init).await;
    }
    async fn receive(&self,stream:&mut TcpStream) {
        if let Ok(size) = stream.read_u64().await {
            let mut buf = vec![0u8; size as usize];
            if let Ok(n) = stream.read(&mut buf).await {
                if n as u64 == size {
                    let rdata = String::from_utf8_lossy(&buf).to_string();
                    if let Ok(com) = from_str::<Command>(&rdata) {
                        match com {
                            Command::Init => {
                                let db = self.db.read().await;
                                for table_name in db.get_names() {
                                    let values = db.select(&table_name).await;
                                    let mut table = table(&table_name);
                                    for id in values.get_ids() {
                                        table |= values.select(id).unwrap();
                                    }
                                    let t = to_vec(&com).unwrap();
                                    let tl = t.len() as u64;
                                    let _ = stream.write_u64(tl).await;
                                    let _ = stream.write_all(&t).await;
                                }
                            }
                            Command::CreateTable(table) => {
                                let mut db = self.db.write().await;
                                db.create_table(table);
                            },
                            Command::DeleteTable(table_name) => {
                                let mut db = self.db.write().await;
                                db.delete_table(&table_name).await;
                            },
                            Command::Insert((table_name,values)) => {
                                let mut db = self.db.write().await;
                                db.insert(&table_name, values).await;
                            },
                            Command::Update((table_name,values)) => {
                                let mut db = self.db.write().await;
                                db.update(&table_name, values).await;
                            },
                            Command::Delete((table_name,ids)) => {
                                let mut db = self.db.write().await;
                                db.dalete(&table_name, ids).await;
                            },
                        }
                    }
                }
            }
        }
    }
    async fn send_links(&self, com: Command) {
        let t = to_vec(&com).unwrap();
        let tl = t.len() as u64;
        let link_target = self.link_target.read().await;
        for addr in link_target.clone() {
            if let Ok(mut socket) = TcpStream::connect(addr).await {
                let _ = socket.write_u64(tl).await.unwrap();
                let _ = socket.write_all(&t).await.unwrap();
                if let Ok(ack) = socket.read_u16().await {
                    if ack != 1 {
                        println!("no-ack: {}",ack);
                    }
                }
            }
        }
    }
    pub async fn get_names(&self) -> Vec<String> {
        let db = self.db.read().await;
        db.get_names()
    }
    pub async fn create_table(&self, table: Table) {
        let com = Command::CreateTable(table.clone());
        let mut db = self.db.write().await;
        db.create_table(table);
        self.send_links(com).await;
    }
    pub async fn delete_table(&self, table_name: &str) {
        let com = Command::DeleteTable(table_name.to_string());
        let mut db = self.db.write().await;
        db.delete_table(table_name).await;
        self.send_links(com).await;
    }
    pub async fn select(&self, table_name: &str) -> Store<Store<TableAnyValue>> {
        let db = self.db.read().await;
        db.select(table_name).await
    }
    pub async fn select_table(&self, table_name: &str) -> Table {
        let db = self.db.read().await;
        db.select_table(table_name).await
    }
    pub async fn insert(&self, table_name: &str, values: Store<Store<TableAnyValue>>) {
        let com = Command::Insert((table_name.to_string(), values.clone()));
        let mut db = self.db.write().await;
        db.insert(table_name, values).await;
        self.send_links(com).await;
    }
    pub async fn update(&self, table_name: &str, values: Store<Store<TableAnyValue>>) {
        let com = Command::Update((table_name.to_string(), values.clone()));
        let mut db = self.db.write().await;
        db.update(table_name, values).await;
        self.send_links(com).await;
    }
    pub async fn dalete(&self, table_name: &str, ids: IDList) {
        let com = Command::Delete((table_name.to_string(), ids.clone()));
        let mut db = self.db.write().await;
        db.dalete(table_name, ids).await;
        self.send_links(com).await;
    }
}

impl Display for RemoteDataBase { 
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.db.try_read().unwrap().clone()))?;
        Ok(())
    }
}