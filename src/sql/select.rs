use std::sync::Arc;

use sqlparser::ast::{Select, TableFactor};

use crate::{Store, Table, TableAnyValue, sql::core::{expr_map, is_true_any}};

pub fn select_table_map(st: &Select) -> String{
    match st.from.first() {
        None => "".to_string(),
        Some(f) => {
            match &f.relation {
                TableFactor::Table { name,.. } => name.to_string(),
                _ => "".to_string()
            }
        }
    }
}

pub fn select_where_map(st: &Select, table: &Table) -> Arc<dyn Fn(Store<TableAnyValue>) -> bool + 'static> {
    let table = table.clone();
    match st.selection.clone() {
        None => Arc::new(|_| { true }),
        Some(expr) => {
            Arc::new(move |value| {
                expr_map(&expr, &table, &value).and_then(|r| Ok(is_true_any(r))).unwrap_or(false)
            })
        }
    }
}
