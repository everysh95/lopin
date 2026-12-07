use sqlparser::{
    ast::{ObjectType, SetExpr, Statement},
    dialect::GenericDialect,
    parser::Parser,
};

use crate::{
    DataBaseError, DataBaseLike, IDListLike, Store, Table, normize_values, op_fn, op_where, sql::{
        create_table::create_table_map,
        delete::{delete_table_map, delete_where_map},
        insert::{insert_table_map, insert_values_map},
        select::select_map,
        update::{update_set_map, update_table_map, update_where_map},
    }, store, wrap_result, wrap_result_store, wrap_result_value,
};

pub async fn run_sql<DB: DataBaseLike>(db: &DB, sql: &str) -> Result<Store<Table>, DataBaseError> {
    let dialect = GenericDialect {};
    let statement_res = Parser::parse_sql(&dialect, sql);
    let mut res_list: Store<Table> = store();
    let statement_list = wrap_result(statement_res)?;
    for statement in statement_list {
        match statement {
            Statement::CreateTable(st) => {
                db.create_table(create_table_map(st)).await?;
            }
            Statement::Insert(st) => {
                let table_name = insert_table_map(&st);
                let table = db.select_table(&table_name).await?;
                let tables = store() | (0, table.clone());
                let values = wrap_result_value(normize_values(&table, insert_values_map(&st,db, &tables).await?))?;
                db.insert(&table_name, values).await?;
            }
            Statement::Update(st) => {
                let table_name = update_table_map(&st);
                let table = db.select_table(&table_name).await?;
                let tables = store() | (0, table.clone());

                let op = update_where_map(&st, &tables);
                let rdata_where = table.view() & op_where(|d| op(d));

                let update_op = update_set_map(&st, &tables);
                let values =
                    wrap_result_store(rdata_where & table.view() << op_fn(move |v| update_op(v)))?;
                db.update(&table_name, values).await?;
            }
            Statement::Delete(st) => {
                let table_name = delete_table_map(&st);

                let table = db.select_table(&table_name).await?;
                let tables = store() | (0, table.clone());

                let op = delete_where_map(&st, &tables);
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
                    let table = select_map(
                        q.as_ref(),
                        st.as_ref(),
                        db,
                        &format!("_{}", res_list.get_next_id()),
                    )
                    .await?;
                    res_list = res_list | Some(table);
                }
            }
            _ => {}
        }
    }
    Ok(res_list)
}
