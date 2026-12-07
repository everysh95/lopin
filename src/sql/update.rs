use std::sync::Arc;

use sqlparser::ast::{TableFactor, Update};

use crate::{DataBaseError, Store, StoreLike, Table, TableAnyValue, create_db_error, normize_value, sql::core::{expr_map, is_true_any}, store, wrap_result_value};

pub fn update_table_map(st: &Update) -> String {
    match st.table.relation.clone() {
        TableFactor::Table { name, .. } => name.to_string(),
        _ => "".to_string(),
    }
}

pub fn update_set_map(st: &Update, tables: &Store<Table>) -> Arc<dyn Fn(Store<TableAnyValue>) -> Result<Store<Option<TableAnyValue>>,DataBaseError> + 'static> {
    let tables = tables.clone();
    let st = st.clone();
    Arc::new(move |value| {
        let mut res = store();
        let value = Some(value);
        let table = tables.select(0).unwrap();
        let table_name = table.get_table_name();
        for aggr in st.assignments.clone() {
            let col = aggr.target.to_string();
            let value = expr_map(&aggr.value, &tables, &value)?;
            let name_ids = table.get_id_by_name(&col);
            let id = name_ids.get(0).ok_or(create_db_error(format!("col not found:{}.{}",&table_name,&col)))?;
            res |= (*id,match value {
                Some(value) => Some(wrap_result_value(normize_value(&table, *id, value))?),
                None => None
            });
        }
        Ok(res)
    })
}

pub fn update_where_map(st: &Update, table: &Store<Table>) -> Arc<dyn Fn(Store<TableAnyValue>) -> bool + 'static> {
    let table = table.clone();
    match st.selection.clone() {
        None => Arc::new(|_| { true }),
        Some(expr) => {
            Arc::new(move |value| {
                expr_map(&expr, &table,&Some(value)).and_then(|r| Ok(is_true_any(r))).unwrap_or(false)
            })
        }
    }
}
