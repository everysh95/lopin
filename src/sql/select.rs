use std::sync::Arc;

use sqlparser::ast::{Select, TableFactor};

use crate::{IDListLike, Store, Table, TableAnyValue, sql::core::{expr_map, is_true_any}, store};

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

pub fn select_col_name_map(st: &Select, table: &Table) -> Store<String> {
    let table = table.clone();
    let st = st.clone();
    let mut res = store();
    for (sti,i) in st.projection.clone().iter().zip(0..st.projection.len()) {
        match sti {
            sqlparser::ast::SelectItem::UnnamedExpr(_) => {
                res = res | Some(format!("col{}",i+1));
            },
            sqlparser::ast::SelectItem::ExprWithAlias { expr:_, alias:s } => {
                res = res | Some(s.value.clone());
            },
            sqlparser::ast::SelectItem::Wildcard(_) => {
                for id in table.get_ids() {
                    res = res | Some(table.get_name(id).unwrap());
                }
            },
            _ => {}
        }
    }
    res
}