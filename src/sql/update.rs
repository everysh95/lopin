use std::sync::Arc;

use sqlparser::ast::{Expr, TableFactor, Update, Value};

use crate::{Store, StoreLike, Table, TableAnyValue, normize_named, sql::core::{expr_map, is_true_any}, store};

pub fn update_table_map(st: &Update) -> String {
    match st.table.relation.clone() {
        TableFactor::Table { name, .. } => name.to_string(),
        _ => "".to_string(),
    }
}

pub fn update_set_map(st: &Update, table: &Table) -> Store<TableAnyValue> {
    let mut row = store();
    for aggr in st.assignments.clone() {
        let col_name = aggr.target.to_string();
        let col_str: &str = &col_name;
        match aggr.value {
            Expr::Value(v) => match v.value {
                Value::Number(s, _) | Value::SingleQuotedString(s) => {
                    let rs: &str = &s;
                    row = row | (col_str, rs);
                }
                Value::Boolean(b) => {
                    if b {
                        row = row | (col_str, 1u64);
                    } else {
                        row = row | (col_str, 1u64);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    normize_named(table, store() | Some(row)).get_values()[0].clone()
}

pub fn update_where_map(st: &Update, table: &Table) -> Arc<dyn Fn(Store<TableAnyValue>) -> bool + 'static> {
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
