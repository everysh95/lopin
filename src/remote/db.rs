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
    DBResult, DataBase, DataBaseLike, IDList, Store, Table, TableAnyValue, database, db_error, wrap_result,
};

#[derive(Debug, Clone)]
pub struct RemoteDataBase {
    db: DataBase,
    link_target: Arc<RwLock<Vec<Arc<RwLock<OwnedWriteHalf>>>>>,
    link_jobs: Arc<RwLock<Vec<JoinHandle<DBResult>>>>,
    link_start_job: Arc<RwLock<Option<JoinHandle<()>>>>,
    link_receiver: Arc<RwLock<mpsc::Receiver<()>>>,
    link_sender: Arc<RwLock<mpsc::Sender<()>>>,
}

pub fn remote_database() -> RemoteDataBase {
    let (sender, receiver) = mpsc::channel::<()>(5);
    RemoteDataBase {
        db: database(),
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
    pub async fn add_link(&self, addr: &str) -> DBResult{
        match TcpStream::connect(addr).await {
            Ok(socket) => {
                self.add_link_steam(socket).await;
            }
            Err(err) => {
                return db_error(format!("{}",err));
            }
        }
        Ok(())
    }
    pub async fn init(&self, remote_addr: &str) -> DBResult{
        self.add_link(remote_addr).await?;
        self.send_link(remote_addr, Command::Init).await?;
        Ok(())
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
                ldb.receive(&mut rw).await?;
            }
        });
        jobs.push(job);
    }
    async fn receive(&self, stream: &mut OwnedReadHalf) -> DBResult{
        let rec_addr = stream
            .peer_addr()
            .and_then(|addr| Ok(addr.to_string()))
            .unwrap_or_default();
        let size = wrap_result(stream.read_u64().await)?;
        let mut buf = vec![0u8; size as usize];
        let n = wrap_result(stream.read(&mut buf).await)?;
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
                        for table_name in self.db.get_names().await {
                            let table = self.select_table(&table_name).await;
                            self.send_link(&rec_addr, Command::CreateTable(table)).await?;
                        }
                        self.send_link(&rec_addr, Command::Ack).await?;
                    }
                    Command::CreateTable(table) => {
                        self.db.create_table(table).await?;
                        self.send_link(&rec_addr, Command::Ack).await?;
                    }
                    Command::DeleteTable(table_name) => {
                        self.db.delete_table(&table_name).await?;
                        self.send_link(&rec_addr, Command::Ack).await?;
                    }
                    Command::Insert((table_name, values)) => {
                        self.db.insert(&table_name, values).await?;
                        self.send_link(&rec_addr, Command::Ack).await?;
                    }
                    Command::Update((table_name, values)) => {
                        self.db.update(&table_name, values).await?;
                        self.send_link(&rec_addr, Command::Ack).await?;
                    }
                    Command::Delete((table_name, ids)) => {
                        self.db.dalete(&table_name, ids).await?;
                        self.send_link(&rec_addr, Command::Ack).await?;
                    }
                }
            }
        }
        Ok(())
    }
    async fn send_links(&self, com: Command) -> DBResult{
        let t = to_vec(&com).unwrap();
        let tl = t.len() as u64;
        let link_target = self.link_target.read().await;
        for ws in link_target.clone() {
            let mut ws = ws.write().await;
            let _ = wrap_result(ws.write_u64(tl).await)?;
            let _ = wrap_result(ws.write_all(&t).await)?;
            if !com.is_ack() {
                let mut rec = self.link_receiver.write().await;
                let _ = rec.recv().await;
            }
        }
        Ok(())
    }
    async fn send_link(&self, addr: &str, com: Command) -> DBResult{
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
                let _ = wrap_result(ws.write_u64(tl).await)?;
                let _ = wrap_result(ws.write_all(&t).await)?;
                if !com.is_ack() {
                    let mut rec = self.link_receiver.write().await;
                    let _ = rec.recv().await;
                }
            }
        }
        Ok(())
    }
}

impl DataBaseLike for RemoteDataBase {
    async fn get_names(&self) -> Vec<String> {
        self.db.get_names().await
    }
    async fn create_table(&self, table: Table) -> DBResult {
        let com = Command::CreateTable(table.clone());
        self.db.create_table(table).await?;
        self.send_links(com).await?;
        Ok(())
    }
    async fn delete_table(&self, table_name: &str) -> DBResult{
        let com = Command::DeleteTable(table_name.to_string());
        self.db.delete_table(table_name).await?;
        self.send_links(com).await?;
        Ok(())
    }
    async fn select(&self, table_name: &str) -> Store<Store<TableAnyValue>> {
        self.db.select(table_name).await
    }
    async fn select_table(&self, table_name: &str) -> Table {
        self.db.select_table(table_name).await
    }
    async fn insert(&self, table_name: &str, values: Store<Store<TableAnyValue>>) -> DBResult {
        let com = Command::Insert((table_name.to_string(), values.clone()));
        self.db.insert(table_name, values).await?;
        self.send_links(com).await?;
        Ok(())
    }
    async fn update(&self, table_name: &str, values: Store<Store<TableAnyValue>>) -> DBResult{
        let com = Command::Update((table_name.to_string(), values.clone()));
        self.db.update(table_name, values).await?;
        self.send_links(com).await?;
        Ok(())
    }
    async fn dalete(&self, table_name: &str, ids: IDList) -> DBResult {
        let com = Command::Delete((table_name.to_string(), ids.clone()));
        self.db.dalete(table_name, ids).await?;
        self.send_links(com).await?;
        Ok(())
    }
}

impl Display for RemoteDataBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.db))?;
        Ok(())
    }
}
