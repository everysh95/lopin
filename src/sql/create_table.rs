use sqlparser::ast::{CreateTable, DataType};

use crate::{Table, col_float, col_int, col_str, col_uint, table};

pub fn create_table_map(st: CreateTable) -> Table {
    let name = st.name.to_string();
    let mut table = table(&name);
    for col in st.columns.into_iter() {
        match col.data_type {
            DataType::Integer(_)
            | DataType::TinyInt(_)
            | DataType::SmallInt(_)
            | DataType::Int(_)
            | DataType::BigInt(_) => {
                let col_name = col.name.to_string();
                table = table | col_int(&col_name);
            }
            DataType::Float(_)
            | DataType::Real
            | DataType::Double(_)
            | DataType::DoublePrecision
            | DataType::Numeric(_) => {
                let col_name = col.name.to_string();
                table = table | col_float(&col_name);
            }
            DataType::IntegerUnsigned(_)
            | DataType::TinyIntUnsigned(_)
            | DataType::SmallIntUnsigned(_)
            | DataType::IntUnsigned(_)
            | DataType::BigIntUnsigned(_) => {
                let col_name = col.name.to_string();
                table = table | col_uint(&col_name);
            }
            DataType::Char(_) | DataType::Varchar(_) | DataType::String(_) | DataType::Text => {
                let col_name = col.name.to_string();
                table = table | col_str(&col_name);
            }
            DataType::Boolean => {
                let col_name = col.name.to_string();
                table = table | col_uint(&col_name);
            }
            DataType::Date
            | DataType::Time(_, _)
            | DataType::Datetime(_)
            | DataType::Timestamp(_, _)
            | DataType::TimestampNtz(_)
            | DataType::Interval {
                fields: _,
                precision: _,
            } => {
                let col_name = col.name.to_string();
                table = table | col_int(&col_name);
            }
            _ => {}
        }
    }
    table
}