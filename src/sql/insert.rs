use sqlparser::ast::{Insert, TableObject::TableName};

use crate::{DataBaseError, DataBaseLike, Store, Table, TableAnyValue, create_db_error, sql::{core::expr_map, select::select_map}, store};

pub fn insert_table_map(st: &Insert) -> String {
    match st.clone().table {
        TableName(v) => v.to_string(),
        _ => "".to_string(),
    }
}

pub async fn insert_values_map<DB: DataBaseLike>(st: &Insert,db: &DB,tables: &Store<Table>) -> Result<Store<Store<TableAnyValue>>,DataBaseError> {
    if let Some(rs) = st.source.clone() {
        match *rs.body.clone() {
            sqlparser::ast::SetExpr::Values(values) => {
                let mut data = store();
                for vl in values.rows {
                    let mut row: Store<TableAnyValue> = store();
                    for (ve,i) in vl.iter().cloned().zip(1..(vl.len() + 1)) {
                        if let Some(v) = expr_map(&ve, tables, &None)? {
                            row = row | (i,v);
                        }
                    }
                    data |= row;
                }
                return Ok(data);
            }
            sqlparser::ast::SetExpr::Select(select) => {
                let table = select_map(rs.as_ref(), select.as_ref(), db, "_").await?;
                return Ok(table.view());
            }
            _ => {
                return Err(create_db_error(format!("unsupported syntax {:?}",rs)));
            }
        }
    }
    Err(create_db_error(format!("no insert src")))
}
