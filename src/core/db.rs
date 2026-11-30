use std::{fmt::Display, sync::Arc};
use tokio::sync::RwLock;

use crate::{IDListLike, Store, StoreLike, Table, TableAnyValue, core::store::IDList, op_fn, op_where, store, table_name};


#[derive(Debug,Clone)]
pub struct DataBase {
    tables: Store<Arc<RwLock<Table>>>,
    table_names: Store<String>
}

pub fn database() -> DataBase {
    DataBase { tables: store(), table_names: store() }
}

impl DataBase {
    pub fn create_table(&mut self,table: Table) {
        let name = table.clone() & table_name();
        if !self.table_names.get_values().contains(&name) {
            let id = self.table_names.get_max_id() + 1;
            self.table_names.insert(id, name);
            self.tables.insert(id, Arc::new(RwLock::new(table)));
        }
    }
    pub async fn delete_table(&mut self,table_name: &str) {
        let ids = self.table_names.clone() & op_where(|n| &n == table_name);
        for id in ids.get_ids() {
            self.table_names.delete(id);
            self.tables.delete(id);
        }
    }
    pub async fn select(&self,table_name: &str) -> Store<Store<TableAnyValue>> {
        (self.table_names.clone() & op_where(|n| &n == table_name) & self.tables.clone()).get_values()[0].read().await.view()
    }
    pub async fn select_table(&self,table_name: &str) -> Table {
        (self.table_names.clone() & op_where(|n| &n == table_name) & self.tables.clone()).get_values()[0].read().await.clone()
    }
    pub async fn insert(&mut self,table_name: &str,values: Store<Store<TableAnyValue>>) {
        let tables = self.table_names.clone() & op_where(|n| &n == table_name) & self.tables.clone();
        let tables_value = tables.get_values();
        let mut t = tables_value[0].write().await;
        for v in values.get_values() {
            *t |= v;
        }
    }
    pub async fn update(&mut self,table_name: &str,values: Store<Store<TableAnyValue>>) {
        let tables = self.table_names.clone() & op_where(|n| &n == table_name) & self.tables.clone();
        let tables_value = tables.get_values();
        let mut t = tables_value[0].write().await;
        *t <<= values;
    }
    pub async fn dalete(&mut self,table_name: &str,ids: IDList) {
        let tables = self.table_names.clone() & op_where(|n| &n == table_name) & self.tables.clone();
        let tables_value = tables.get_values();
        let mut t = tables_value[0].write().await;
        for id in ids.get_ids() {
            t.delete(id);
        }
    }
    pub fn get_names(&self) -> Vec<String> {
        self.table_names.get_values()
    }
}

impl Display for DataBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tables = self.tables.clone() << op_fn(|rt: Arc<RwLock<Table>>| rt.try_read().unwrap().clone());
        f.write_fmt(format_args!("{}", tables))?;
        Ok(())
    }
}
