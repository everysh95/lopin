use std::sync::Arc;

use sqlparser::ast::{Delete, FromTable, TableFactor};

use crate::{Store, Table, TableAnyValue, sql::core::{expr_map, is_true_any}};

pub fn delete_table_map(st: &Delete) -> String {
    let r =match &st.from {
        FromTable::WithFromKeyword(v) => v.first().unwrap().relation.clone(),
        FromTable::WithoutKeyword(v) => v.first().unwrap().relation.clone(),
    };
    match r {
        TableFactor::Table { name, .. } => name.to_string(),
        _ => "".to_string(),
    }
}

pub fn delete_where_map(st: &Delete, table: &Table) -> Arc<dyn Fn(Store<TableAnyValue>) -> bool + 'static> {
    let table = table.clone();
    match st.selection.clone() {
        None => Arc::new(|_| { true }),
        Some(expr) => {
            Arc::new(move |value| {
                expr_map(&expr, &(table.skeleton("_") | value)).and_then(|r| Ok(is_true_any(r))).unwrap_or(false)
            })
        }
    }
}
