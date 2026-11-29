use sqlparser::ast::{Expr, Insert, TableObject::TableName};

use crate::{Store, TableAnyValue, sql::core::value_map, store};

pub fn insert_table_map(st: &Insert) -> String {
    match st.clone().table {
        TableName(v) => v.to_string(),
        _ => "".to_string(),
    }
}

pub fn insert_values_map(st: &Insert) -> Store<Store<TableAnyValue>> {
    let mut data = store();
    if let Some(rs) = st.source.clone() {
        match *rs.body {
            sqlparser::ast::SetExpr::Values(values) => {
                for vl in values.rows {
                    let mut row: Store<TableAnyValue> = store();
                    for (ve,i) in vl.iter().cloned().zip(1..(vl.len() + 1)) {
                        match ve {
                            Expr::Value(v) =>  {
                                if let Some(v) = value_map(v.value) {
                                    row = row | (i,v);
                                }
                            }
                            _ => {}
                        }
                    }
                    data |= row;
                }
            }
            _ => {}
        }
    }
    data
}
