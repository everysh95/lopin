use std::sync::Arc;

use sqlparser::ast::{OrderBy, OrderBySort, Query, Select, TableFactor};

use crate::{DataBaseError, DataBaseLike, IDListLike, Store, StoreLike, Table, TableAnyValue, col_float, col_int, col_str, col_uint, normize_values, op_fn, op_where, sql::core::{expr_map, is_true_any}, store, wrap_result_value};


pub async fn select_map<DB: DataBaseLike>(q: &Query,st: &Select,db: &DB,name:&str) -> Result<Table,DataBaseError>{
    let table_name = select_table_map(st);
    let table = db.select_table(&table_name).await?;
    let tables = store() | (0,table.clone());

    let op = select_where_map(&st, &tables);
    let ids = table.view() & op_where(|d| op(d));

    let col_op = select_col_map(&st, &tables);
    let col_names = select_col_name_map(&st, &table);
    let (limit, offset) = select_lim_map(q);
    let order_op = match q.order_by.clone() {
        Some(ost) => Some(select_order_by_map(&ost, &tables)),
        None => None,
    };

    let values = ids & table.view() << col_op;
    let mut table = crate::table(&name);
    for sid in col_names.get_ids() {
        let name = col_names.select(sid).unwrap();
        let col = (values.clone()
            << op_fn(move |s: Store<TableAnyValue>| s.select(sid)))
        .get_values();
        if col.len() == 0 {
            table = table | col_str(&name);
        }
        if col.iter().any(|col| match col {
            Some(col) => match col {
                TableAnyValue::StringValue(_) => true,
                _ => false,
            },
            None => false,
        }) {
            table = table | col_str(&name);
        }
        if col.iter().any(|col| match col {
            Some(col) => match col {
                TableAnyValue::FloatValue(_) => true,
                _ => false,
            },
            None => false,
        }) {
            table = table | col_float(&name);
        }
        if col.iter().any(|col| match col {
            Some(col) => match col {
                TableAnyValue::IntValue(_) => true,
                _ => false,
            },
            None => false,
        }) {
            table = table | col_int(&name);
        }
        if col.iter().any(|col| match col {
            Some(col) => match col {
                TableAnyValue::UintValue(_) => true,
                _ => false,
            },
            None => false,
        }) {
            table = table | col_uint(&name);
        }
    }
    let values = wrap_result_value(normize_values(&table, values))?;
    let mut ids: Vec<_> = values
        .get_ids()
        .iter()
        .cloned()
        .zip(values.get_values())
        .collect();
    if let Some(ost) = order_op {
        ids.sort_by_key(|(_, value)| ost(value.clone()));
    }
    if let Some(offset) = offset {
        ids = ids[offset..].to_vec();
    }
    if let Some(limit) = limit {
        ids = ids[..limit].to_vec();
    }
    for (id, _) in ids {
        table |= values.select(id).unwrap();
    }
    Ok(table)
}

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

pub fn select_where_map(st: &Select, table: &Store<Table>) -> Arc<dyn Fn(Store<TableAnyValue>) -> bool + 'static> {
    let table = table.clone();
    match st.selection.clone() {
        None => Arc::new(|_| { true }),
        Some(expr) => {
            Arc::new(move |value| {
                let value = Some(value);
                expr_map(&expr, &table, &value).and_then(|r| Ok(is_true_any(r))).unwrap_or(false)
            })
        }
    }
}

pub fn select_col_map(st: &Select, table: &Store<Table>) -> Arc<dyn Fn(Store<TableAnyValue>) -> Store<TableAnyValue> + 'static> {
    let table = table.clone();
    let st = st.clone();
    Arc::new(move |value| {
        let mut res = store();
        let value = Some(value);
        for sti in st.projection.clone() {
            match sti {
                sqlparser::ast::SelectItem::UnnamedExpr(expr) => {
                    res = res | expr_map(&expr, &table, &value).ok().and_then(|a| a)
                },
                sqlparser::ast::SelectItem::ExprWithAlias { expr, alias:_ } => {
                    res = res | expr_map(&expr, &table, &value).ok().and_then(|a| a)
                },
                sqlparser::ast::SelectItem::Wildcard(_) => {
                    return value.unwrap_or(store());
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
                for id in table.get_col_names().get_ids() {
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
            sqlparser::ast::LimitClause::LimitOffset { limit, offset, limit_by:_ } => {
                let limit = limit.and_then(|exp| expr_map(&exp,&store(),&None).ok().and_then(|p| p)).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                let offset = offset.and_then(|offset| expr_map(&offset.value,&store(),&None).ok().and_then(|p| p)).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                return (limit,offset);
            }
            sqlparser::ast::LimitClause::OffsetCommaLimit { offset, limit } => {
                let limit = expr_map(&limit,&store(),&None).ok().and_then(|p| p).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                let offset = expr_map(&offset,&store(),&None).ok().and_then(|p| p).and_then(|p| match p {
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

pub fn select_order_by_map(st: &OrderBy, table: &Store<Table>) -> Arc<dyn Fn(Store<TableAnyValue>) -> Store<(TableAnyValue,OrderBySort)>> {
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
                let value = Some(value);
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
