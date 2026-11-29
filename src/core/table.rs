use std::{cmp::Ordering::{self, Equal, Greater, Less}, fmt::Display, ops::{BitAnd, BitOr, BitOrAssign, ShlAssign, }}
;

use crate::{
    Store, StoreLike, TableAnyValue::{FloatValue, IntValue, StringValue, UintValue}, core::store::IDListLike, op_set, op_where, store,
};

#[derive(Debug, Clone)]
pub struct Table {
    table_name: String,
    int_store: Store<Store<i64>>,
    uint_store: Store<Store<u64>>,
    float_store: Store<Store<f64>>,
    str_store: Store<Store<String>>,
    col_name: Store<String>,
    max_sid: usize,
    max_id: usize,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum TableAnyValue {
    IntValue(i64),
    UintValue(u64),
    FloatValue(f64),
    StringValue(String),
}

impl PartialEq<i64> for TableAnyValue {
    fn eq(&self, other: &i64) -> bool {
        match self.clone() {
           IntValue(v)  => &v == other,
           _ => false
        }
    }
}
impl PartialEq<u64> for TableAnyValue {
    fn eq(&self, other: &u64) -> bool {
        match self.clone() {
           UintValue(v)  => &v == other,
           _ => false
        }
    }
}
impl PartialEq<f64> for TableAnyValue {
    fn eq(&self, other: &f64) -> bool {
        match self.clone() {
           FloatValue(v)  => &v == other,
           _ => false
        }
    }
}
impl PartialEq<String> for TableAnyValue {
    fn eq(&self, other: &String) -> bool {
        match self.clone() {
           StringValue(v)  => &v == other,
           _ => false
        }
    }
}

impl PartialEq<&str> for TableAnyValue {
    fn eq(&self, other: &&str) -> bool {
        self == &other.to_string()
    }
}

impl Table {
    pub fn select(self: &Self, id: usize) -> Store<TableAnyValue> {
        let mut values: Store<TableAnyValue> = store();
        for sid in self.int_store.get_ids() {
            if let Some(v) =
                self.int_store
                .select(sid)
                .unwrap()
                .select(id)
            {
                values = values | ( sid, IntValue(v))
            }
        }
        for sid in self.uint_store.get_ids() {
            if let Some(v) =
                self.uint_store
                .select(sid)
                .unwrap()
                .select(id)
            {
                values = values | ( sid, UintValue(v))
            }
        }
        for sid in self.float_store.get_ids() {
            if let Some(v) =
                self.float_store
                .select(sid)
                .unwrap()
                .select(id)
            {
                values = values | ( sid, FloatValue(v))
            }
        }
        for sid in self.str_store.get_ids() {
            if let Some(v) =
                self.str_store
                .select(sid)
                .unwrap()
                .select(id)
            {
                values = values | ( sid, StringValue(v))
            }
        }
        values
    }
    pub fn view(self: &Self) -> Store<Store<TableAnyValue>> {
        let mut vtable: Store<Store<TableAnyValue>> = store();
        for id in (0..self.max_id).map(|i| i + 1) {
            vtable = vtable | (id, self.select(id))
        }
        vtable
    }
    pub fn delete(self: &mut Self, id: usize) {
        for sid in self.int_store.get_ids() {
            let mut s = self.int_store.select(sid).unwrap();
            s.delete(id);
            self.int_store.update(sid, s);
        }
        for sid in self.uint_store.get_ids() {
            let mut s = self.uint_store.select(sid).unwrap();
            s.delete(id);
            self.uint_store.update(sid, s);
        }
        for sid in self.float_store.get_ids() {
            let mut s = self.float_store.select(sid).unwrap();
            s.delete(id);
            self.float_store.update(sid, s);
        }
        for sid in self.str_store.get_ids() {
            let mut s = self.str_store.select(sid).unwrap();
            s.delete(id);
            self.str_store.update(sid, s);
        }
    }
    pub fn get_table_name(&self) -> String {
        self.table_name.clone()
    }
    pub fn get_name(&self, sid: usize) -> Option<String> {
        self.col_name.select(sid)
    }
    pub fn get_id_by_name(&self, name: &str) -> Vec<usize> {
        (self.col_name.clone() & op_where(|n| &n == name)).get_ids()
    }
}

impl Display for Table{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let store = self.view();
        let mut ids = store.get_ids();
        ids.sort();
        let mut texts = vec![];
        let max_id = self.get_max_id();
        let col_texts: Vec<_> = self.get_ids().iter().map(|id| self.get_name(*id).unwrap()).collect();
        let mut max_len: Vec<_> = col_texts.iter().map(|r| if r.len() < 5 {5} else {r.len()}).collect();
        for id in ids {
            let row = store.select(id).unwrap();
            let ids = 1..(max_id + 1);
            let row_texts: Vec<_> = ids.map(|id| {
                let v = row.select(id.clone());
                match v {
                    None => "null".to_string(),
                    Some(v) => {
                        match v {
                            TableAnyValue::IntValue(v) => v.to_string(),
                            TableAnyValue::UintValue(v) => v.to_string(),
                            TableAnyValue::FloatValue(v) => v.to_string(),
                            TableAnyValue::StringValue(v) => format!(r#""{}""#,v),
                        }
                    }
                }
            }).collect();
            max_len = (0..max_len.len()).map(|r| 
                if max_len[r] < row_texts[r].len() {
                    row_texts[r].len()
                } else {
                    max_len[r]
                }
            ).collect();
            texts.push(row_texts);
        }
        let col_padded: Vec<_> = (0..col_texts.len()).map(|i| format!("{:<width$}", col_texts[i], width = max_len[i])).collect();
        let col_sp: Vec<_> = (0..col_texts.len()).map(|i| format!(":{}", "-".repeat(max_len[i]-1))).collect();
        let mut text_padded:Vec<Vec<String>> = vec![];
        for text_unpad in texts {
            let text_padded_r: Vec<_> = (0..text_unpad.len()).map(|i| format!("{:<width$}", text_unpad[i], width = max_len[i])).collect();
            text_padded.push(text_padded_r);
        }
        f.write_fmt(format_args!("# {}\n", self.get_table_name()))?;
        {
            let row_text = format!("|{}|\n",col_padded.join("|"));
            f.write_str(&row_text)?;
        }
        {
            let row_text = format!("|{}|\n",col_sp.join("|"));
            f.write_str(&row_text)?;
        }
        for row_texts in text_padded {
            let row_text = format!("|{}|\n",row_texts.join("|"));
            f.write_str(&row_text)?;
        }
        Ok(())
    }
}

impl Display for Store<Table> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for id in self.get_ids() {
            let table = self.select(id).unwrap();
            f.write_fmt(format_args!("{}", table))?;
        }
        Ok(())
    }
}

impl IDListLike for Table {
    fn get_ids(self: &Self) -> Vec<usize> {
        self.col_name.get_ids()
    }
}

pub fn normize_values(table: &Table,values: Store<Store<TableAnyValue>>) -> Store<Store<TableAnyValue>> {
    let mut res: Store<Store<TableAnyValue>> = store();
    for id in values.get_ids() {
        let val = values.select(id).unwrap();
        let mut rval: Store<TableAnyValue> = store();
        for sid in table.int_store.get_ids() {
            match val.select(sid) {
                Some(v) => {    
                    match v {
                        TableAnyValue::StringValue(s) => {
                            if let Ok(v)  = s.parse::<i64>() {
                                rval = rval | (sid, TableAnyValue::IntValue(v));
                            }
                        }
                        TableAnyValue::FloatValue(v) => {
                            rval = rval | (sid,TableAnyValue::IntValue(v as i64));
                        }
                        TableAnyValue::IntValue(v) => {
                            rval = rval | (sid,TableAnyValue::IntValue(v));
                        }
                        TableAnyValue::UintValue(v) => {
                            rval = rval | (sid,TableAnyValue::IntValue(v as i64));
                        }
                    }
                }
                None => {}
            }
        }
        for sid in table.uint_store.get_ids() {
            match val.select(sid) {
                Some(v) => {    
                    match v {
                        TableAnyValue::StringValue(s) => {
                            if let Ok(v)  = s.parse::<u64>() {
                                rval = rval | (sid, TableAnyValue::UintValue(v));
                            }
                        }
                        TableAnyValue::FloatValue(v) => {
                            rval = rval | (sid, TableAnyValue::UintValue(v as u64));
                        }
                        TableAnyValue::IntValue(v) => {
                            rval = rval | (sid, TableAnyValue::UintValue(v as u64));
                        }
                        TableAnyValue::UintValue(v) => {
                            rval = rval | (sid, TableAnyValue::UintValue(v));
                        }
                    }
                }
                None => {}
            }
        }
        for sid in table.float_store.get_ids() {
            match val.select(sid) {
                Some(v) => {    
                    match v {
                        TableAnyValue::StringValue(s) => {
                            if let Ok(v)  = s.parse::<f64>() {
                                rval = rval | (sid, TableAnyValue::FloatValue(v));
                            }
                        }
                        TableAnyValue::FloatValue(v) => {
                            rval = rval | (sid, TableAnyValue::FloatValue(v));
                        }
                        TableAnyValue::IntValue(v) => {
                            rval = rval | (sid, TableAnyValue::FloatValue(v as f64));
                        }
                        TableAnyValue::UintValue(v) => {
                            rval = rval | (sid, TableAnyValue::FloatValue(v as f64));
                        }
                    }
                }
                None => {}
            }
        }
        for sid in table.str_store.get_ids() {
            match val.select(sid) {
                Some(v) => {    
                    match v {
                        TableAnyValue::StringValue(s) => {
                            rval = rval | (sid, TableAnyValue::StringValue(s));
                        }
                        TableAnyValue::FloatValue(v) => {
                            rval = rval | (sid, TableAnyValue::StringValue(v.to_string()));
                        }
                        TableAnyValue::IntValue(v) => {
                            rval = rval | (sid, TableAnyValue::StringValue(v.to_string()));
                        }
                        TableAnyValue::UintValue(v) => {
                            rval = rval | (sid, TableAnyValue::StringValue(v.to_string()));
                        }
                    }
                }
                None => {}
            }
        }
        res = res | (id,rval);
    }
    res
}

pub fn normize_named(table: &Table,named_values: Store<Store<(String,TableAnyValue)>>) -> Store<Store<TableAnyValue>> {
    let mut res: Store<Store<TableAnyValue>> = store();
    for id in named_values.get_ids() {
        let val = named_values.select(id).unwrap();
        let mut rval: Store<TableAnyValue> = store();
        for (name,val) in val.get_values() {
            let ids = table.col_name.clone() & op_where(|s| &s == &name);
            if let Some(id) = ids.get_ids().get(0) {
                rval = rval | (*id, val);
            }
        }
        res = res | (id,rval);
    }
    normize_values(table,res)
}

pub struct OpSelect(usize);

pub fn select(id: usize) -> OpSelect {
    OpSelect(id)
}

impl BitAnd<OpSelect> for Table {
    type Output = Store<TableAnyValue>;
    fn bitand(self, rhs: OpSelect) -> Self::Output {
        self.select(rhs.0)
    }
}

impl BitAnd<Table> for OpSelect {
    type Output = Store<TableAnyValue>;
    fn bitand(self, rhs: Table) -> Self::Output {
        rhs & self
    }
}

pub struct OpView;

pub fn view() -> OpView {
    OpView
}

impl BitAnd<OpView> for Table {
    type Output = Store<Store<TableAnyValue>>;

    fn bitand(self, _rhs: OpView) -> Self::Output {
        self.view()
    }
}

impl BitAnd<Table> for OpView {
    type Output = Store<Store<TableAnyValue>>;

    fn bitand(self, rhs: Table) -> Self::Output {
        rhs & self
    }
}

pub struct OpIntStore;

pub fn int_store() -> OpIntStore {
    OpIntStore
}

impl BitAnd<OpIntStore> for Table {
    type Output = Store<Store<i64>>;
    fn bitand(self, _: OpIntStore) -> Self::Output {
        self.int_store.clone()
    }
}

impl BitAnd<Table> for OpIntStore {
    type Output = Store<Store<i64>>;
    fn bitand(self, rhs: Table) -> Self::Output {
        rhs & self
    }
}

pub struct OpUintStore;

pub fn uint_store() -> OpUintStore {
    OpUintStore
}

impl BitAnd<OpUintStore> for Table {
    type Output = Store<Store<u64>>;
    fn bitand(self, _: OpUintStore) -> Self::Output {
        self.uint_store.clone()
    }
}

impl BitAnd<Table> for OpUintStore {
    type Output = Store<Store<u64>>;
    fn bitand(self, rhs: Table) -> Self::Output {
        rhs & self
    }
}

pub struct OpFloatStore;

pub fn float_store() -> OpFloatStore {
    OpFloatStore
}

impl BitAnd<OpFloatStore> for Table {
    type Output = Store<Store<f64>>;
    fn bitand(self, _: OpFloatStore) -> Self::Output {
        self.float_store.clone()
    }
}

impl BitAnd<Table> for OpFloatStore {
    type Output = Store<Store<f64>>;
    fn bitand(self, rhs: Table) -> Self::Output {
        rhs & self
    }
}

pub struct OpStrStore;

pub fn str_store() -> OpStrStore {
    OpStrStore
}

impl BitAnd<OpStrStore> for Table {
    type Output = Store<Store<String>>;
    fn bitand(self, _: OpStrStore) -> Self::Output {
        self.str_store.clone()
    }
}

impl BitAnd<Table> for OpStrStore {
    type Output = Store<Store<String>>;
    fn bitand(self, rhs: Table) -> Self::Output {
        rhs & self
    }
}

pub struct OpColNames;

pub fn col_names() -> OpColNames {
    OpColNames
}

impl BitAnd<OpColNames> for Table {
    type Output = Store<String>;
    fn bitand(self, _rhs: OpColNames) -> Self::Output {
        self.col_name.clone()
    }
}

impl BitAnd<Table> for OpColNames {
    type Output = Store<String>;
    fn bitand(self, rhs: Table) -> Self::Output {
        rhs & self
    }
}
pub struct OpTableName;

pub fn table_name() -> OpTableName {
    OpTableName
}

impl BitAnd<OpTableName> for Table {
    type Output = String;
    fn bitand(self, _rhs: OpTableName) -> Self::Output {
        self.table_name.clone()
    }
}

impl BitAnd<Table> for OpTableName {
    type Output = String;
    fn bitand(self, rhs: Table) -> Self::Output {
        rhs & self
    }
}

impl BitOr<Store<Store<i64>>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<Store<i64>>) -> Self::Output {
        let mut res = self;
        res.max_sid = if res.max_sid < rhs.get_max_id() {
            rhs.get_max_id()
        } else {
            res.max_sid
        };
        for id in rhs.get_ids() {
            res.int_store = res.int_store | (id, rhs.select(id).unwrap());
            res.max_id = if res.max_id < rhs.select(id).unwrap().get_max_id() {
                rhs.get_max_id()
            } else {
                res.max_id
            };
        }
        res
    }
}

impl BitOr<Store<Store<u64>>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<Store<u64>>) -> Self::Output {
        let mut res = self;
        res.max_sid = if res.max_sid < rhs.get_max_id() {
            rhs.get_max_id()
        } else {
            res.max_sid
        };
        for id in rhs.get_ids() {
            res.uint_store = res.uint_store | (id, rhs.select(id).unwrap());
            res.max_id = if res.max_id < rhs.select(id).unwrap().get_max_id() {
                rhs.get_max_id()
            } else {
                res.max_id
            };
        }
        res
    }
}

impl BitOr<Store<Store<f64>>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<Store<f64>>) -> Self::Output {
        let mut res = self;
        res.max_sid = if res.max_sid < rhs.get_max_id() {
            rhs.get_max_id()
        } else {
            res.max_sid
        };
        for id in rhs.get_ids() {
            res.float_store = res.float_store | (id, rhs.select(id).unwrap());
            res.max_id = if res.max_id < rhs.select(id).unwrap().get_max_id() {
                rhs.get_max_id()
            } else {
                res.max_id
            };
        }
        res
    }
}

impl BitOr<Store<Store<String>>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<Store<String>>) -> Self::Output {
        let mut res = self;
        res.max_sid = if res.max_sid < rhs.get_max_id() {
            rhs.get_max_id()
        } else {
            res.max_sid
        };
        for id in rhs.get_ids() {
            res.str_store = res.str_store | (id, rhs.select(id).unwrap());
            res.max_id = if res.max_id < rhs.select(id).unwrap().get_max_id() {
                rhs.get_max_id()
            } else {
                res.max_id
            };
        }
        res
    }
}

impl BitOr<Store<String>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<String>) -> Self::Output {
        let mut res = self;
        res.max_sid = if res.max_sid < rhs.get_max_id() {
            rhs.get_max_id()
        } else {
            res.max_sid
        };
        for id in rhs.get_ids() {
            res.col_name = res.col_name | (id, rhs.select(id).unwrap());
        }
        res
    }
}

impl BitOr<(String, Store<i64>)> for Table {
    type Output = Table;
    fn bitor(self, rhs: (String, Store<i64>)) -> Self::Output {
        let (name, store) = rhs;
        let mut result = self;
        result.max_sid = result.max_sid + 1;
        result.col_name = result.col_name | (result.max_sid, name);
        result.int_store = result.int_store | (result.max_sid, store);
        result
    }
}

impl BitOr<(String, Store<u64>)> for Table {
    type Output = Table;
    fn bitor(self, rhs: (String, Store<u64>)) -> Self::Output {
        let (name, store) = rhs;
        let mut result = self;
        result.max_sid = result.max_sid + 1;
        result.col_name = result.col_name | (result.max_sid, name);
        result.uint_store = result.uint_store | (result.max_sid, store);
        result
    }
}

impl BitOr<(String, Store<f64>)> for Table {
    type Output = Table;
    fn bitor(self, rhs: (String, Store<f64>)) -> Self::Output {
        let (name, store) = rhs;
        let mut result = self;
        result.max_sid = result.max_sid + 1;
        result.col_name = result.col_name | (result.max_sid, name);
        result.float_store = result.float_store | (result.max_sid, store);
        result
    }
}

impl BitOr<(String, Store<String>)> for Table {
    type Output = Table;
    fn bitor(self, rhs: (String, Store<String>)) -> Self::Output {
        let (name, store) = rhs;
        let mut result = self;
        result.max_sid = result.max_sid + 1;
        result.col_name = result.col_name | (result.max_sid, name);
        result.str_store = result.str_store | (result.max_sid, store);
        result
    }
}

pub fn table(name: &str) -> Table {
    Table {
        table_name: name.to_string(),
        int_store: store(),
        uint_store: store(),
        float_store: store(),
        str_store: store(),
        col_name: store(),
        max_id: 0,
        max_sid: 0,
    }
}

pub fn col_int(name: &str) -> (String, Store<i64>) {
    (name.to_string(), store())
}

pub fn col_uint(name: &str) -> (String, Store<u64>) {
    (name.to_string(), store())
}

pub fn col_float(name: &str) -> (String, Store<f64>) {
    (name.to_string(), store())
}

pub fn col_str(name: &str) -> (String, Store<String>) {
    (name.to_string(), store())
}

impl BitOr<(&str, i64)> for Store<(String, TableAnyValue)> {
    type Output = Store<(String, TableAnyValue)>;
    fn bitor(self, rhs: (&str, i64)) -> Self::Output {
        let (k, v) = rhs;
        self | Some((k.to_string(), TableAnyValue::IntValue(v)))
    }
}
impl BitOr<(&str, u64)> for Store<(String, TableAnyValue)> {
    type Output = Store<(String, TableAnyValue)>;
    fn bitor(self, rhs: (&str, u64)) -> Self::Output {
        let (k, v) = rhs;
        self | Some((k.to_string(), TableAnyValue::UintValue(v)))
    }
}

impl BitOr<(&str, f64)> for Store<(String, TableAnyValue)> {
    type Output = Store<(String, TableAnyValue)>;
    fn bitor(self, rhs: (&str, f64)) -> Self::Output {
        let (k, v) = rhs;
        self | Some((k.to_string(), TableAnyValue::FloatValue(v)))
    }
}

impl BitOr<(&str, &str)> for Store<(String, TableAnyValue)> {
    type Output = Store<(String, TableAnyValue)>;
    fn bitor(self, rhs: (&str, &str)) -> Self::Output {
        let (k, v) = rhs;
        self | Some((k.to_string(), TableAnyValue::StringValue(v.to_string())))
    }
}

impl BitOrAssign<Store<(String, TableAnyValue)>> for Table {
    fn bitor_assign(&mut self, rhs: Store<(String, TableAnyValue)>) {
        self.max_id = self.max_id + 1;
        for index in 0..rhs.get_max_id() {
            let kv = rhs.select(index + 1).unwrap();
            let (name, value) = kv;
            match value {
                TableAnyValue::IntValue(v) => {
                    self.int_store <<= self.col_name.clone()
                        & op_where(|s| &s == &name)
                        & self.int_store.clone()
                        << op_set(|s| s | (self.max_id, v.clone()));
                }
                TableAnyValue::UintValue(v) => {
                    self.uint_store <<= self.col_name.clone()
                        & op_where(|s| &s == &name)
                        & self.uint_store.clone()
                        << op_set(|s| s | (self.max_id, v.clone()));
                }
                TableAnyValue::FloatValue(v) => {
                    self.float_store <<= self.col_name.clone()
                        & op_where(|s| &s == &name)
                        & self.float_store.clone()
                        << op_set(|s| s | (self.max_id, v.clone()));
                }
                TableAnyValue::StringValue(v) => {
                    self.str_store <<= self.col_name.clone()
                        & op_where(|s| &s == &name)
                        & self.str_store.clone()
                        << op_set(|s| s | (self.max_id, v.clone()));
                }
            };
        }
    }
}

impl BitOr<Store<(String, TableAnyValue)>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<(String, TableAnyValue)>) -> Self::Output {
        let mut res = self;
        res |= rhs;
        res
    }
}

impl BitOr<i64> for Store<TableAnyValue> {
    type Output = Store<TableAnyValue>;
    fn bitor(self, rhs: i64) -> Self::Output {
        self | Some(TableAnyValue::IntValue(rhs))
    }
}
impl BitOr<u64> for Store<TableAnyValue> {
    type Output = Store<TableAnyValue>;
    fn bitor(self, rhs: u64) -> Self::Output {
        self | Some(TableAnyValue::UintValue(rhs))
    }
}

impl BitOr<f64> for Store<TableAnyValue> {
    type Output = Store<TableAnyValue>;
    fn bitor(self, rhs: f64) -> Self::Output {
        self | Some(TableAnyValue::FloatValue(rhs))
    }
}

impl BitOr<&str> for Store<TableAnyValue> {
    type Output = Store<TableAnyValue>;
    fn bitor(self, rhs: &str) -> Self::Output {
        self | Some(TableAnyValue::StringValue(rhs.to_string()))
    }
}

impl BitOrAssign<Store<TableAnyValue>> for Table {
    fn bitor_assign(&mut self, rhs: Store<TableAnyValue>) {
        self.max_id = self.max_id + 1;
        for id in rhs.get_ids() {
            let value = rhs.select(id).unwrap();
            match value {
                TableAnyValue::IntValue(v) => {
                    let mut s = self.int_store.select(id).unwrap().clone();
                    s = s | (self.max_id, v.clone());
                    self.int_store.update(id, s);
                }
                TableAnyValue::UintValue(v) => {
                    let mut s = self.uint_store.select(id).unwrap().clone();
                    s = s | (self.max_id, v.clone());
                    self.uint_store.update(id, s);
                }
                TableAnyValue::FloatValue(v) => {
                    let mut s = self.float_store.select(id).unwrap().clone();
                    s = s | (self.max_id, v.clone());
                    self.float_store.update(id, s);
                }
                TableAnyValue::StringValue(v) => {
                    let mut s = self.str_store.select(id).unwrap().clone();
                    s = s | (self.max_id, v.clone());
                    self.str_store.update(id, s);
                }
            };
        }
    }
}

impl BitOr<Store<TableAnyValue>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<TableAnyValue>) -> Self::Output {
        let mut res = self;
        res |= rhs;
        res
    }
}

impl ShlAssign<Store<Store<TableAnyValue>>> for Table {
    fn shl_assign(&mut self, rhs: Store<Store<TableAnyValue>>) {
        for id in rhs.get_ids() {
            let row = rhs.select(id).unwrap();
            for sid in row.get_ids() {
                let value = row.select(sid).unwrap();
                match value {
                    TableAnyValue::IntValue(v) => {
                        let mut s = self.int_store.select(sid).unwrap().clone();
                        s <<= store() | (id, v.clone());
                        self.int_store.update(sid, s);
                    }
                    TableAnyValue::UintValue(v) => {
                        let mut s = self.uint_store.select(sid).unwrap().clone();
                        s <<= store() | (id, v.clone());
                        self.uint_store.update(sid, s);
                    }
                    TableAnyValue::FloatValue(v) => {
                        let mut s = self.float_store.select(sid).unwrap().clone();
                        s <<= store() | (id, v.clone());
                        self.float_store.update(sid, s);
                    }
                    TableAnyValue::StringValue(v) => {
                        let mut s = self.str_store.select(sid).unwrap().clone();
                        s <<= store() | (id, v.clone());
                        self.str_store.update(sid, s);
                    }
                }
            };
        }
    }
}

fn type_fix(a: TableAnyValue,b: TableAnyValue,r: bool) -> (TableAnyValue,TableAnyValue) {
    match a {
        FloatValue(a) => {
            match b {
                FloatValue(b) => (FloatValue(a),FloatValue(b)),
                IntValue(b) => (FloatValue(a),FloatValue(b as f64)),
                UintValue(b) => (FloatValue(a),FloatValue(b as f64)),
                StringValue(b) => if r {
                    type_fix(FloatValue(a), try_parse_any(b), false)
                } else {
                    (StringValue(a.to_string()),StringValue(b))
                } ,
            }
        }
        IntValue(a) => {
            match b {
                FloatValue(b) => (FloatValue(a as f64),FloatValue(b)),
                IntValue(b) => (IntValue(a),IntValue(b)),
                UintValue(b) => (IntValue(a),IntValue(b as i64)),
                StringValue(b) => if r {
                    type_fix(IntValue(a), try_parse_any(b), false)
                } else {
                    (StringValue(a.to_string()),StringValue(b))
                } ,
            }
        },
        UintValue(a) => {
            match b {
                FloatValue(b) => (FloatValue(a as f64),FloatValue(b)),
                IntValue(b) => (IntValue(a as i64),IntValue(b)),
                UintValue(b) => (UintValue(a),UintValue(b)),
                StringValue(b) => if r {
                    type_fix(UintValue(a), try_parse_any(b), false)
                } else {
                    (StringValue(a.to_string()),StringValue(b))
                } ,
            }
        },
        StringValue(a) => {
            match b {
                StringValue(b) => (StringValue(a),StringValue(b)),
                _ => if r { type_fix(try_parse_any(a), b, false)
                } else {
                    match b {
                        FloatValue(b) => (StringValue(a),StringValue(b.to_string())),
                        IntValue(b) => (StringValue(a),StringValue(b.to_string())),
                        UintValue(b) => (StringValue(a),StringValue(b.to_string())),
                        _ => panic!()
                    }
                }
            }
        }
    }
}

fn try_parse_any(s: String) -> TableAnyValue {
    if let Ok(v) = s.parse() {
        return UintValue(v);
    }
    if let Ok(v) = s.parse() {
        return IntValue(v);
    }
    if let Ok(v) = s.parse() {
        return FloatValue(v);
    }
    StringValue(s)
}

