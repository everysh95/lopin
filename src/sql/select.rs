use std::{cmp::Ordering::Equal, sync::Arc};

use sqlparser::ast::{Expr, OrderBy, OrderBySort::{self, Desc}, Query, Select, TableFactor, Value};

use crate::{IDListLike, Store, Table, TableAnyValue::{self, StringValue}, op_fn, sql::core::{expr_map, expr_only_map, is_true_any}, store};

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
            sqlparser::ast::SelectItem::UnnamedExpr(expr) => {
                match expr {
                    sqlparser::ast::Expr::Identifier(id) => {
                        res = res | Some(id.value.clone());
                    }
                    _ => {
                        res = res | Some(format!("col{}",i+1));
                    }
                }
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

pub fn select_lim_map(st: &Query) -> (Option<usize>,Option<usize>) {
    if let Some(limit_expr) = st.limit_clause.clone() {
        let _ = match limit_expr {
            sqlparser::ast::LimitClause::LimitOffset { limit, offset, limit_by } => {
                let limit = limit.and_then(|exp| expr_only_map(&exp).ok().and_then(|p| p)).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                let offset = offset.and_then(|offset| expr_only_map(&offset.value).ok().and_then(|p| p)).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                return (limit,offset);
            }
            sqlparser::ast::LimitClause::OffsetCommaLimit { offset, limit } => {
                let limit = expr_only_map(&limit).ok().and_then(|p| p).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                let offset = expr_only_map(&offset).ok().and_then(|p| p).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                return (limit,offset);
            },
        };
    } else {
        return (None,None);
    };
}

pub fn select_order_by_map(st: &OrderBy, table: &Table) -> Arc<dyn Fn(Store<TableAnyValue>) -> Store<(TableAnyValue,OrderBySort)>> {
    let table = table.clone();
    let st = st.clone();
    match st.kind {
        sqlparser::ast::OrderByKind::All(_) => {
            Arc::new(move |value| {
                value << op_fn(|v| (v,OrderBySort::Asc))
            })
        }
        sqlparser::ast::OrderByKind::Expressions(exprs) => {
            Arc::new(move |value| {
                let mut row = store();
                for exp in exprs.clone() {
                    if let Some(v) = expr_map(&exp.expr, &table, &value).ok().and_then(|v| v) {
                        row = row | Some((v,exp.options.sort.unwrap_or(OrderBySort::Asc)));
                    }
                }
                row
            })
        }
    }
}
