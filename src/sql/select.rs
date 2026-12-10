use std::sync::Arc;

use sqlparser::ast::{Expr, JoinOperator, ObjectName, OrderBy, OrderBySort, Query, Select, TableFactor, TableWithJoins};

use crate::{DataBaseError, DataBaseLike, IDListLike, Store, StoreLike, Table, TableAnyValue, col_float, col_int, col_str, col_uint, create_db_error, normize_values, op_fn, op_where, sql::core::{expr_map, is_true_any}, store, table, wrap_result_store, wrap_result_value};


pub async fn select_map<DB: DataBaseLike>(q: &Query,st: &Select,db: &DB,name:&str) -> Result<Table,DataBaseError>{
    let tj = select_table_map(st)?;
    let table = select_join_map(&tj,db).await?;

    let op = select_where_map(&st, &table);
    let ids = table.view() & op_where(|d| op(d));

    let col_op = select_col_map(&st, &table);
    let col_names = select_col_name_map(&st, &table)?;
    let (limit, offset) = select_lim_map(q);
    let order_op = match q.order_by.clone() {
        Some(ost) => Some(select_order_by_map(&ost, &table)),
        None => None,
    };

    let values = wrap_result_store(ids & table.view() << col_op)?;
    let mut table = infer_table(&name, &col_names, &values).await;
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

pub fn select_table_map(st: &Select) -> Result<TableWithJoins,DataBaseError>{
    match st.from.first() {
        None => Err(create_db_error(format!("expected from"))),
        Some(f) => Ok(f.clone())
    }
}

async fn factor_table<DB: DataBaseLike>(f: &TableFactor, db: &DB) -> Result<Table,DataBaseError> {
    match f {
        TableFactor::Table { name,alias,.. } => {
            let table_name = name.to_string();
            match alias {
                Some(a) => {
                    let name = a.name.value.to_string();
                    let t = db.select_table(&table_name).await?;
                    Ok(t.rename(&name))
                }
                None => {
                    db.select_table(&table_name).await
                }
            }
        },
        s => Err(create_db_error(format!("unsupport syntax: {:?}",s)))
    }
}

pub async fn select_join_map<DB: DataBaseLike>(f: &TableWithJoins, db: &DB) -> Result<Table,DataBaseError>{
    let res_base = factor_table(&f.relation, db).await?;
    let mut res_table = res_base.col_prefix(&format!("{}.",res_base.get_table_name()));
    for j in f.joins.iter().cloned() {
        let (expr, ljoin,rjoin) = join_op_map(&j.join_operator)?;
        let ltable = res_table.clone();
        let lvalues = ltable.view();
        let rtable = factor_table(&j.relation,db).await?;
        let rvalues = rtable.view();

        let loff = ltable.get_max_sid();
        let all_cols = ltable.skeleton("_").join_col(&rtable.col_prefix(&format!("{}.",rtable.get_table_name())));
        let mut jtable = all_cols.clone();

        for id in lvalues.get_ids() {
            let lvr = lvalues.select(id).unwrap();
            let rids = rvalues.clone() & op_where(|rvr:Store<TableAnyValue>| {
                expr_map(&expr, &(all_cols.clone() | (lvr.clone() | (rvr >> loff))))
                .and_then(|r| Ok(is_true_any(r)))
                .unwrap_or(false)
            });
            for rid in rids.get_ids() {
                let rvr = rvalues.select(rid).unwrap();
                jtable |= lvr.clone() | (rvr >> loff);
            }
            if ljoin && rids.get_ids().len() == 0 {
                jtable |= lvr.clone();
            }
        }
        if rjoin {
            for rid in rvalues.get_ids() {
                let rvr = rvalues.select(rid).unwrap();
                let lids = lvalues.clone() & op_where(|lvr: Store<TableAnyValue> | {
                    expr_map(&expr, &(all_cols.clone() | (lvr.clone() | (rvr.clone() >> loff))))
                    .and_then(|r| Ok(is_true_any(r)))
                    .unwrap_or(false)
                });
                if lids.get_ids().len() == 0 {
                    jtable |= rvr.clone() >> loff;
                }
            }
        }
        res_table = jtable;
    }
    Ok(res_table)
}

fn join_op_map(op: &JoinOperator) -> Result<(Expr,bool,bool),DataBaseError> {
    let (c,l,r) = match op {
        sqlparser::ast::JoinOperator::Join(join_constraint) | 
        sqlparser::ast::JoinOperator::Inner(join_constraint) => {
            (join_constraint,false,false)
        },
        sqlparser::ast::JoinOperator::Left(join_constraint) |
        sqlparser::ast::JoinOperator::LeftOuter(join_constraint) => {
            (join_constraint,true,false)
        }
        sqlparser::ast::JoinOperator::Right(join_constraint) |
        sqlparser::ast::JoinOperator::RightOuter(join_constraint) => {
            (join_constraint,false,true)
        }
        sqlparser::ast::JoinOperator::FullOuter(join_constraint) => {
            (join_constraint,true,true)
        },
        // sqlparser::ast::JoinOperator::CrossJoin(join_constraint) => todo!(),
        unsupport => {return Err(create_db_error(format!("no support op: {:?}", unsupport)));}
    };
    match c {
        sqlparser::ast::JoinConstraint::On(expr) => {
            Ok((expr.clone(),l,r))
        }
        sqlparser::ast::JoinConstraint::None => {
            Err(create_db_error(format!("expected on")))
        }
        u => {
            Err(create_db_error(format!("unsupported syntax: {:?}",u)))
        }
    }

}

pub async fn infer_table(table_name: &str,col_names: &Store<String>,values: &Store<Store<TableAnyValue>>) -> Table {
    let mut table = crate::table(table_name);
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
    table
}

pub fn select_where_map(st: &Select, table: &Table) -> Arc<dyn Fn(Store<TableAnyValue>) -> bool + 'static> {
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

pub fn select_col_map(st: &Select, table: &Table) -> Arc<dyn Fn(Store<TableAnyValue>) -> Result<Store<TableAnyValue>,DataBaseError> + 'static> {
    let table = table.clone();
    let st = st.clone();
    Arc::new(move |value| {
        let mut res = store();
        let value = Some(value);
        for sti in st.projection.clone() {
            match sti {
                sqlparser::ast::SelectItem::UnnamedExpr(expr) => {
                    res = res | expr_map(&expr, &table)?;
                },
                sqlparser::ast::SelectItem::ExprWithAlias { expr, alias:_ } => {
                    res = res | expr_map(&expr, &table)?;
                },
                sqlparser::ast::SelectItem::Wildcard(_) => {
                    return Ok(value.clone().unwrap_or(store()));
                },
                sqlparser::ast::SelectItem::QualifiedWildcard(k,_ ) => {
                    match k {
                        sqlparser::ast::SelectItemQualifiedWildcardKind::Expr(_) => {},
                        sqlparser::ast::SelectItemQualifiedWildcardKind::ObjectName(ObjectName(parts)) => {
                            let table_name = parts.get(0).unwrap().to_string();
                            let cids = table.get_col_names() & op_where(|s: String| s.starts_with(&format!("{}.",&table_name)));
                            if cids.get_ids().len() == 0 {
                                return Err(create_db_error(format!("table not found:{}",&table_name)));
                            }
                            res = res | cids & value.clone().unwrap_or(store());
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(res)
    })
}

pub fn select_col_name_map(st: &Select, table: &Table) -> Result<Store<String>,DataBaseError> {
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
                    sqlparser::ast::Expr::CompoundIdentifier(ids) => {
                        res = res | Some(ids.get(1).ok_or(create_db_error(format!("no select col")))?.value.clone());
                    }
                    _ => {
                        res = res | Some(format!("_{}",i+1));
                    }
                }
            },
            sqlparser::ast::SelectItem::ExprWithAlias { expr:_, alias:s } => {
                res = res | Some(s.value.clone());
            },
            sqlparser::ast::SelectItem::Wildcard(_) => {
                for id in table.get_col_names().get_ids() {
                    let tcol_name = table.get_name(id).unwrap();
                    let col_names: Vec<_> = tcol_name.splitn(2, ".").map(|r| r.to_string()).collect();
                    let col_name = col_names.get(1).unwrap_or(col_names.get(0).unwrap()).clone();
                    res = res | Some(col_name);
                }
            },
            sqlparser::ast::SelectItem::QualifiedWildcard(k,_ ) => {
                match k {
                    sqlparser::ast::SelectItemQualifiedWildcardKind::Expr(_) => {},
                    sqlparser::ast::SelectItemQualifiedWildcardKind::ObjectName(ObjectName(parts)) => {
                        let table_name = parts.get(0).ok_or(create_db_error(format!("no select table")))?.to_string();
                        let ref_col_names = table.get_col_names() & op_where(|s: String| s.starts_with(&format!("{}.",&table_name))) & table.get_col_names();
                        for id in ref_col_names.get_ids() {
                            let tcol_name = ref_col_names.select(id).unwrap();
                            let col_names :Vec<_> = tcol_name.splitn(2, ".").map(|r| r.to_string()).collect();
                            let col_name = col_names.get(1).unwrap_or(col_names.get(0).unwrap()).clone();
                            res = res | Some(col_name);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(res)
}

pub fn select_lim_map(st: &Query) -> (Option<usize>,Option<usize>) {
    if let Some(limit_expr) = st.limit_clause.clone() {
        let _ = match limit_expr {
            sqlparser::ast::LimitClause::LimitOffset { limit, offset, limit_by:_ } => {
                let limit = limit.and_then(|exp| expr_map(&exp,&table("_")).ok().and_then(|p| p)).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                let offset = offset.and_then(|offset| expr_map(&offset.value,&table("_")).ok().and_then(|p| p)).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                return (limit,offset);
            }
            sqlparser::ast::LimitClause::OffsetCommaLimit { offset, limit } => {
                let limit = expr_map(&limit,&table("_")).ok().and_then(|p| p).and_then(|p| match p {
                    TableAnyValue::FloatValue(v) => Some(v as usize),
                    TableAnyValue::IntValue(v) => Some(v as usize),
                    TableAnyValue::UintValue(v) => Some(v as usize),
                    TableAnyValue::StringValue(v) => v.parse::<usize>().ok()
                });
                let offset = expr_map(&offset,&table("_")).ok().and_then(|p| p).and_then(|p| match p {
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
                    if let Some(v) = expr_map(&exp.expr, &(table.skeleton("_") | value.clone())).ok().and_then(|v| v) {
                        row = row | Some((v,exp.options.sort.unwrap_or(OrderBySort::Asc)));
                    }
                }
                row
            })
        }
    }
}
