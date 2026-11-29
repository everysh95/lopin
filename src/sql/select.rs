use std::sync::Arc;

use sqlparser::ast::{Select, TableFactor};

use crate::{Store, Table, TableAnyValue, sql::core::{expr_map, is_true_any}, store};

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

pub fn select_col_map(st: &Select, table: &Table) -> Arc<dyn Fn(Store<TableAnyValue>) -> Store<TableAnyValue> + 'static> {
    let table = table.clone();
    let st = st.clone();
    Arc::new(move |value| {
        let mut res = store();
        for sti in st.projection.clone() {
            match sti {
                sqlparser::ast::SelectItem::UnnamedExpr(expr) => {
                    res = res | expr_map(&expr, &table, &value).ok().and_then(|a| a)
                },
                sqlparser::ast::SelectItem::ExprWithAlias { expr, alias:_ } => {
                    res = res | expr_map(&expr, &table, &value).ok().and_then(|a| a)
                },
                sqlparser::ast::SelectItem::Wildcard(_) => {
                    return value;
                },
                _ => {}
            }
        }
        res
    })
}
