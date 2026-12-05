use sqlparser::{
    ast::{ObjectType, SetExpr, Statement},
    dialect::GenericDialect,
    parser::Parser,
};

use crate::{
    DataBaseError, DataBaseLike, IDListLike, Store, StoreLike, Table, TableAnyValue::{self, FloatValue, IntValue, StringValue, UintValue}, col_float, col_int, col_str, col_uint, db_error, normize_values, op_fn, op_set, op_where, sql::{
        create_table::create_table_map,
        delete::{delete_table_map, delete_where_map},
        insert::{insert_table_map, insert_values_map},
        select::{
            select_col_map, select_col_name_map, select_lim_map, select_order_by_map,
            select_table_map, select_where_map,
        },
        update::{update_set_map, update_table_map, update_where_map},
    }, store,
};

pub async fn run_sql<DB: DataBaseLike>(db: &DB, sql: &str) -> Result<Store<Table>,DataBaseError> {
    let dialect = GenericDialect {};
    let statement_res = Parser::parse_sql(&dialect, sql);
    let mut res_list: Store<Table> = store();
    match statement_res {
        Err(err) => {
            db_error(format!("{}",err))?;
        }
        Ok(statement_list) => {
            for statement in statement_list {
                match statement {
                    Statement::CreateTable(st) => {
                        db.create_table(create_table_map(st)).await?;
                    }
                    Statement::Insert(st) => {
                        let table_name = insert_table_map(&st);
                        let table = db.select_table(&table_name).await;
                        let values = normize_values(&table, insert_values_map(&st));
                        db.insert(&table_name, values).await?;
                    }
                    Statement::Update(st) => {
                        let table_name = update_table_map(&st);
                        let table = db.select_table(&table_name).await;

                        let op = update_where_map(&st, &table);
                        let rdata_where = table.view() & op_where(|d| op(d));

                        let row = update_set_map(&st, &table);
                        let values = rdata_where & table.view() << op_set(|_| row.clone());
                        db.update(&table_name, values).await?;
                    }
                    Statement::Delete(st) => {
                        let table_name = delete_table_map(&st);

                        let table = db.select_table(&table_name).await;

                        let op = delete_where_map(&st, &table);
                        let ids = table.view() & op_where(|d| op(d));
                        db.dalete(&table_name, ids).await?;
                    }
                    Statement::Drop {
                        object_type,
                        if_exists: _,
                        names,
                        ..
                    } => {
                        if object_type == ObjectType::Table {
                            for table_name_obj in names {
                                let table_name = table_name_obj.to_string();
                                db.delete_table(&table_name).await?;
                            }
                        }
                    }
                    Statement::Query(q) => {
                        if let SetExpr::Select(st) = *q.clone().body {
                            let table_name = select_table_map(st.as_ref());
                            let table = db.select_table(&table_name).await;

                            let op = select_where_map(&st, &table);
                            let ids = table.view() & op_where(|d| op(d));

                            let col_op = select_col_map(&st, &table);
                            let col_names = select_col_name_map(&st, &table);
                            let (limit, offset) = select_lim_map(q.as_ref());
                            let order_op = match q.order_by {
                                Some(ost) => Some(select_order_by_map(&ost, &table)),
                                None => None,
                            };

                            let values = ids & table.view() << col_op;
                            let mut table =
                                crate::table(&format!("table{}", res_list.get_next_id()));
                            for sid in col_names.get_ids() {
                                let name = col_names.select(sid).unwrap();
                                let col = (values.clone()
                                    << op_fn(move |s: Store<TableAnyValue>| s.select(sid)))
                                .get_values();
                                if col.iter().any(|col| match col {
                                    Some(col) => match col {
                                        StringValue(_) => true,
                                        _ => false,
                                    },
                                    None => false,
                                }) {
                                    table = table | col_str(&name);
                                }
                                if col.iter().any(|col| match col {
                                    Some(col) => match col {
                                        FloatValue(_) => true,
                                        _ => false,
                                    },
                                    None => false,
                                }) {
                                    table = table | col_float(&name);
                                }
                                if col.iter().any(|col| match col {
                                    Some(col) => match col {
                                        IntValue(_) => true,
                                        _ => false,
                                    },
                                    None => false,
                                }) {
                                    table = table | col_int(&name);
                                }
                                if col.iter().any(|col| match col {
                                    Some(col) => match col {
                                        UintValue(_) => true,
                                        _ => false,
                                    },
                                    None => false,
                                }) {
                                    table = table | col_uint(&name);
                                }
                            }
                            let values = normize_values(&table, values);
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
                            res_list = res_list | Some(table);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(res_list)
}
