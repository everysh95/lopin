use std::{fmt::{Debug, Display}, sync::Arc};
use tokio::sync::RwLock;

use crate::{IDListLike, Store, StoreLike, Table, TableAnyValue, col_int, core::store::IDList, op_fn, op_where, store, table};

#[derive(Debug,Clone)]
pub struct DataBaseError {
    msg: String
}

pub type DBResult = Result<(),DataBaseError>;
pub type TableResult = Result<Table,DataBaseError>;

pub fn db_error(msg: String) -> DBResult {
    Err(DataBaseError { msg })
}

pub fn create_db_error(msg: String) -> DataBaseError {
    DataBaseError { msg }
}

pub fn wrap_result<R,T: Display>(r : Result<R,T>) -> Result<R,DataBaseError> {
    match r {
        Ok(r) => Ok(r),
        Err(err) => Err(DataBaseError{msg: format!("{}",err)})
    }
}

pub fn wrap_result_debug<R,T: Debug>(r : Result<R,T>) -> Result<R,DataBaseError> {
    match r {
        Ok(r) => Ok(r),
        Err(err) => Err(DataBaseError{msg: format!("{:?}",err)})
    }
}

pub fn wrap_result_store<R: Clone>(r: Store<Result<R,DataBaseError>>) -> Result<Store<R>,DataBaseError> {
    let mut s = store();
    for id in r.get_ids() {
        let value = r.select(id).unwrap()?;
        s |= (id,value);
    }
    Ok(s)
}

pub fn wrap_result_value<R>(r : Result<R,TableAnyValue>) -> Result<R,DataBaseError> {
    match r {
        Ok(r) => Ok(r),
        Err(err) => Err(DataBaseError{msg: format!("convert err:{:?}",err)})
    }
}


impl DataBaseError {
    pub fn get_msg(&self) -> String {
        self.msg.clone()
    }
}

impl Display for DataBaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.get_msg())
    }
}

pub trait DataBaseLike {
    fn create_table(&self,table: Table) -> impl std::future::Future<Output = DBResult> + Send;
    fn delete_table(&self,table_name: &str) -> impl std::future::Future<Output = DBResult> + Send;
    fn select(&self,table_name: &str) -> impl std::future::Future<Output = TableResult> + Send;
    fn select_tmp(&self) -> impl std::future::Future<Output = TableResult> + Send;
    fn insert(&self,table_name: &str,values: Store<Store<TableAnyValue>>) -> impl std::future::Future<Output = DBResult> + Send;
    fn update(&self,table_name: &str,values: Store<Store<Option<TableAnyValue>>>) -> impl std::future::Future<Output = DBResult> + Send;
    fn dalete(&self,table_name: &str,ids: IDList) -> impl std::future::Future<Output = DBResult> + Send;
    fn get_names(&self) -> impl std::future::Future<Output = Vec<String>> + Send;
}

#[derive(Debug,Clone)]
pub struct DataBase {
    tables: Arc<RwLock<Store<Arc<RwLock<Table>>>>>,
    table_names: Arc<RwLock<Store<String>>>
}

pub fn database() -> DataBase {
    DataBase { tables:Arc::new(RwLock::new(store())), table_names: Arc::new(RwLock::new(store())) }
}

impl DataBaseLike for DataBase {
    async fn create_table(&self,table: Table) -> DBResult{
        let name = table.get_table_name();
        let mut tables = self.tables.write().await;
        let mut table_names = self.table_names.write().await;
        if !table_names.get_values().contains(&name) {
            let id = table_names.get_max_id() + 1;
            table_names.insert(id, name);
            tables.insert(id, Arc::new(RwLock::new(table)));
        }
        Ok(())
    }
    async fn delete_table(&self,table_name: &str) -> DBResult{
        let mut tables = self.tables.write().await;
        let mut table_names = self.table_names.write().await;
        let ids = table_names.clone() & op_where(|n| &n == table_name);
        for id in ids.get_ids() {
            table_names.delete(id);
            tables.delete(id);
        }
        Ok(())
    }
    async fn select(&self,table_name: &str) -> TableResult{
        match (self.table_names.read().await.clone() & op_where(|n| &n == table_name) & self.tables.read().await.clone()).get_values().get(0)
        {
            Some(r) => {
                Ok(r.read().await.clone())
            },
            None => {
                Err(create_db_error(format!("table {} not found",table_name)))
            }
        }
    }
    async fn select_tmp(&self) -> TableResult {
        Ok((table("") | col_int("")) | (store() | 1 as i64))
    }
    async fn insert(&self,table_name: &str,values: Store<Store<TableAnyValue>>) -> DBResult{
        let tables = self.tables.read().await;
        let table_names = self.table_names.read().await;
        let tables = table_names.clone() & op_where(|n| &n == table_name) & tables.clone();
        let tables_value = tables.get_values();
        let mut t = tables_value[0].write().await;
        for v in values.get_values() {
            *t |= v;
        }
        Ok(())
    }
    async fn update(&self,table_name: &str,values: Store<Store<Option<TableAnyValue>>>) -> DBResult{
        let tables = self.tables.read().await;
        let table_names = self.table_names.read().await;
        let tables = table_names.clone() & op_where(|n| &n == table_name) & tables.clone();
        let tables_value = tables.get_values();
        let mut t = tables_value[0].write().await;
        *t <<= values;
        Ok(())
    }
    async fn dalete(&self,table_name: &str,ids: IDList) -> DBResult{
        let tables = self.tables.read().await;
        let table_names = self.table_names.read().await;
        let tables = table_names.clone() & op_where(|n| &n == table_name) & tables.clone();
        let tables_value = tables.get_values();
        let mut t = tables_value[0].write().await;
        for id in ids.get_ids() {
            t.delete(id);
        }
        Ok(())
    }
    async fn get_names(&self) -> Vec<String> {
        self.table_names.read().await.get_values()
    }
}

impl Display for DataBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tables = self.tables.try_read().unwrap().clone() << op_fn(|rt: Arc<RwLock<Table>>| rt.try_read().unwrap().clone());
        f.write_fmt(format_args!("{}", tables))?;
        Ok(())
    }
}
