use std::{fmt::Display, sync::Arc};

use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_vec};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{
        tcp::{OwnedReadHalf, OwnedWriteHalf},
        TcpListener, TcpStream,
    },
    sync::{mpsc, RwLock},
    task::JoinHandle,
};

use crate::{
    database, remote::db::Command::CreateTable, DataBase, IDList, Store, Table, TableAnyValue,
};

#[derive(Debug, Clone)]
pub struct RemoteDataBase {
    db: Arc<RwLock<DataBase>>,
    link_target: Arc<RwLock<Vec<Arc<RwLock<OwnedWriteHalf>>>>>,
    link_jobs: Arc<RwLock<Vec<JoinHandle<()>>>>,
    link_start_job: Arc<RwLock<Option<JoinHandle<()>>>>,
    link_receiver: Arc<RwLock<mpsc::Receiver<()>>>,
    link_sender: Arc<RwLock<mpsc::Sender<()>>>,
}

pub fn remote_database() -> RemoteDataBase {
    let (sender, receiver) = mpsc::channel::<()>(5);
    RemoteDataBase {
        db: Arc::new(RwLock::new(database())),
        link_target: Arc::new(RwLock::new(vec![])),
        link_jobs: Arc::new(RwLock::new(vec![])),
        link_start_job: Arc::new(RwLock::new(None)),
        link_receiver: Arc::new(RwLock::new(receiver)),
        link_sender: Arc::new(RwLock::new(sender)),
    }
}

#[derive(Debug, Serialize, Deserialize)]
enum Command {
    Init,
    Ack,
    CreateTable(Table),
    DeleteTable(String),
    Insert((String, Store<Store<TableAnyValue>>)),
    Update((String, Store<Store<TableAnyValue>>)),
    Delete((String, IDList)),
}

impl Command {
    pub fn is_ack(&self) -> bool {
        match self {
            Command::Ack => true,
            _ => false,
        }
    }
}

impl RemoteDataBase {
    pub async fn add_link(&self, addr: &str) {
        match TcpStream::connect(addr).await {
            Ok(socket) => {
                self.add_link_steam(socket).await;
            }
            Err(err) => {
                println!("{:?}", err)
            }
        }
    }
    pub async fn init(&self, remote_addr: &str) {
        self.add_link(remote_addr).await;
        self.send_link(remote_addr, Command::Init).await;
    }
    pub async fn link_start(&self, lisen_addr: &str) {
        {
            let rlsj = self.link_start_job.read().await;
            if let Some(lsj) = rlsj.as_ref() {
                lsj.abort();
            }
        }
        let ldb = self.clone();
        let laddr = lisen_addr.to_string();
        let lisener = TcpListener::bind(&laddr).await.unwrap();
        let job = tokio::spawn(async move {
            loop {
                let (socket, _) = lisener.accept().await.unwrap();
                ldb.add_link_steam(socket).await;
            }
        });
        {
            let mut rlsj = self.link_start_job.write().await;
            *rlsj = Some(job);
        }
    }
    pub async fn link_wait(&self) {
        let mut jobs = self.link_jobs.write().await;
        for job in jobs.iter_mut() {
            let _ = job.await;
        }
        {
            let mut rlsj = self.link_start_job.write().await;
            if let Some(lsj) = rlsj.as_mut() {
                let _ = lsj.await;
            }
        }
    }
    pub async fn link_stop(&self) {
        let mut jobs = self.link_jobs.write().await;
        for job in jobs.iter_mut() {
            let _ = job.abort();
        }
        {
            let mut rlsj = self.link_start_job.write().await;
            if let Some(lsj) = rlsj.as_mut() {
                let _ = lsj.abort();
            }
        }
    }

    async fn add_link_steam(&self, socket: TcpStream) {
        let ldb = self.clone();
        let mut jobs = self.link_jobs.write().await;
        let (mut rw, ws) = socket.into_split();
        {
            let mut link_taerget = self.link_target.write().await;
            link_taerget.push(Arc::new(RwLock::new(ws)));
        }
        let job = tokio::spawn(async move {
            loop {
                ldb.receive(&mut rw).await;
            }
        });
        jobs.push(job);
    }
    async fn receive(&self, stream: &mut OwnedReadHalf) {
        let rec_addr = stream
            .peer_addr()
            .and_then(|addr| Ok(addr.to_string()))
            .unwrap_or_default();
        if let Ok(size) = stream.read_u64().await {
            let mut buf = vec![0u8; size as usize];
            if let Ok(n) = stream.read(&mut buf).await {
                if n as u64 == size {
                    let rdata = String::from_utf8_lossy(&buf).to_string();
                    if let Ok(com) = from_str::<Command>(&rdata) {
                        match com {
                            Command::Ack => {
                                {
                                    let sender = self.link_sender.read().await;
                                    let _ = sender.send(()).await;
                                }
                            }
                            Command::Init => {
                                let db = self.db.read().await;
                                for table_name in db.get_names() {
                                    let table = self.select_table(&table_name).await;
                                    self.send_link(&rec_addr, CreateTable(table)).await;
                                }
                                self.send_link(&rec_addr, Command::Ack).await;
                            }
                            Command::CreateTable(table) => {
                                let mut db = self.db.write().await;
                                db.create_table(table);
                                self.send_link(&rec_addr, Command::Ack).await;
                            }
                            Command::DeleteTable(table_name) => {
                                let mut db = self.db.write().await;
                                db.delete_table(&table_name).await;
                                self.send_link(&rec_addr, Command::Ack).await;
                            }
                            Command::Insert((table_name, values)) => {
                                let mut db = self.db.write().await;
                                db.insert(&table_name, values).await;
                                self.send_link(&rec_addr, Command::Ack).await;
                            }
                            Command::Update((table_name, values)) => {
                                let mut db = self.db.write().await;
                                db.update(&table_name, values).await;
                                self.send_link(&rec_addr, Command::Ack).await;
                            }
                            Command::Delete((table_name, ids)) => {
                                let mut db = self.db.write().await;
                                db.dalete(&table_name, ids).await;
                                self.send_link(&rec_addr, Command::Ack).await;
                            }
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
        for ws in link_target.clone() {
            let mut ws = ws.write().await;
            let _ = ws.write_u64(tl).await.unwrap();
            let _ = ws.write_all(&t).await.unwrap();
            if !com.is_ack() {
                let mut rec = self.link_receiver.write().await;
                let _ = rec.recv().await;
            }
        }
    }
    async fn send_link(&self, addr: &str, com: Command) {
        let t = to_vec(&com).unwrap();
        let tl = t.len() as u64;
        let link_target = self.link_target.read().await;
        for ws in link_target.clone() {
            let mut ws = ws.write().await;
            let taddr = ws
                .peer_addr()
                .and_then(|addr| Ok(addr.to_string()))
                .unwrap_or_default();
            if addr == &taddr {
                let _ = ws.write_u64(tl).await.unwrap();
                let _ = ws.write_all(&t).await.unwrap();
                if !com.is_ack() {
                    let mut rec = self.link_receiver.write().await;
                    let _ = rec.recv().await;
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
