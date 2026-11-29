use sqlparser::{ast::{ObjectType, SetExpr, Statement}, dialect::GenericDialect, parser::Parser};

use crate::{DataBase, Store, TableAnyValue, normize_values, op_set, op_where, remote::db::RemoteDataBase, sql::{create_table::create_table_map, delete::{delete_table_map, delete_where_map}, insert::{insert_table_map, insert_values_map}, select::{select_col_map, select_table_map, select_where_map}, update::{update_set_map, update_table_map, update_where_map}}, store};

impl DataBase {
    pub async fn sql(&mut self,sql: &str) -> Store<Store<Store<TableAnyValue>>> {
        let dialect = GenericDialect {};
        let statement_res = Parser::parse_sql(&dialect, sql);
        let mut res_list : Store<Store<Store<TableAnyValue>>> = store();
        match statement_res {
            Err(err) => {
                println!("error:{}",err);
            },
            Ok(statement_list) => {
                for statement in statement_list {
                    match statement {
                        Statement::CreateTable(st) => {
                            self.create_table(create_table_map(st));
                        }
                        Statement::Insert(st) => {
                            let table_name = insert_table_map(&st);
                            let table = self.select_table(&table_name).await;
                            let values = normize_values(&table,insert_values_map(&st));
                            self.insert(&table_name, values).await;
                        }
                        Statement::Update(st) => {
                            let table_name = update_table_map(&st);
                            let table = self.select_table(&table_name).await;

                            let op = update_where_map(&st, &table);
                            let rdata_where = table.view() & op_where(|d| {
                                op(d)
                            });

                            let row = update_set_map(&st,&table);
                            let values = rdata_where & table.view() << op_set(|_| row.clone());
                            self.update(&table_name, values).await;
                        }
                        Statement::Delete(st) => {
                            let table_name = delete_table_map(&st);

                            let table = self.select_table(&table_name).await;

                            let op = delete_where_map(&st, &table);
                            let ids = table.view() & op_where(|d| {
                                op(d)
                            });
                            self.dalete(&table_name, ids).await;
                        }
                        Statement::Drop { object_type, if_exists:_ , names, ..} => {
                            if object_type == ObjectType::Table {
                                for table_name_obj in names {
                                    let table_name = table_name_obj.to_string();
                                    self.delete_table(&table_name).await;
                                }
                            }
                        }
                        Statement::Query(st) => {
                            if let SetExpr::Select(st) = *st.body {
                                let table_name = select_table_map(st.as_ref());
                                let table = self.select_table(&table_name).await;

                                let op = select_where_map(&st, &table);
                                let ids = table.view() & op_where(|d| {
                                    op(d)
                                });

                                let col_op = select_col_map(&st, &table);

                                res_list = res_list | Some(ids & table.view() << col_op)
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        res_list
    }
}

impl RemoteDataBase {
    pub async fn sql(&self,sql: &str) -> Store<Store<Store<TableAnyValue>>> {
        let dialect = GenericDialect {};
        let statement_res = Parser::parse_sql(&dialect, sql);
        let mut res_list : Store<Store<Store<TableAnyValue>>> = store();
        match statement_res {
            Err(err) => {
                println!("error:{}",err);
            },
            Ok(statement_list) => {
                for statement in statement_list {
                    match statement {
                        Statement::CreateTable(st) => {
                            self.create_table(create_table_map(st)).await;
                        }
                        Statement::Insert(st) => {
                            let table_name = insert_table_map(&st);
                            let table = self.select_table(&table_name).await;
                            let values = normize_values(&table,insert_values_map(&st));
                            self.insert(&table_name, values).await;
                        }
                        Statement::Update(st) => {
                            let table_name = update_table_map(&st);
                            let table = self.select_table(&table_name).await;

                            let op = update_where_map(&st, &table);
                            let rdata_where = table.view() & op_where(|d| {
                                op(d)
                            });

                            let row = update_set_map(&st,&table);
                            let values = rdata_where & table.view() << op_set(|_| row.clone());
                            self.update(&table_name, values).await;
                        }
                        Statement::Delete(st) => {
                            let table_name = delete_table_map(&st);

                            let table = self.select_table(&table_name).await;

                            let op = delete_where_map(&st, &table);
                            let ids = table.view() & op_where(|d| {
                                op(d)
                            });
                            self.dalete(&table_name, ids).await;
                        }
                        Statement::Drop { object_type, if_exists:_ , names, ..} => {
                            if object_type == ObjectType::Table {
                                for table_name_obj in names {
                                    let table_name = table_name_obj.to_string();
                                    self.delete_table(&table_name).await;
                                }
                            }
                        }
                        Statement::Query(st) => {
                            if let SetExpr::Select(st) = *st.body {
                                let table_name = select_table_map(st.as_ref());
                                let table = self.select_table(&table_name).await;

                                let op = select_where_map(&st, &table);
                                let ids = table.view() & op_where(|d| {
                                    op(d)
                                });

                                let col_op = select_col_map(&st, &table);

                                res_list = res_list | Some(ids & table.view() << col_op)
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        res_list
    }
}
