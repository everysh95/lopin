use std::{fmt::Display, ops::{BitOr, BitOrAssign, ShlAssign, }}
;

use crate::{
    Store, StoreLike, TableAnyValue::{FloatValue, IntValue, StringValue, UintValue}, core::store::IDListLike, op_set, op_where, store,
};

#[derive(Debug, Clone)]
pub struct Table {
    table_name: String,
    id_store: Store<()>,
    int_store: Store<Store<i64>>,
    uint_store: Store<Store<u64>>,
    float_store: Store<Store<f64>>,
    str_store: Store<Store<String>>,
    col_name: Store<String>,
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

impl IDListLike for Table {
    fn get_ids(self: &Self) -> Vec<usize> {
        self.id_store.get_ids()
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
        for id in self.get_ids() {
            let s = self.select(id);
            if s.get_ids().len() > 0 {
                vtable = vtable | (id, s)
            }
        }
        vtable
    }
    pub fn rename(&self,table_name: &str) -> Table {
        let mut res = self.clone();
        res.table_name = table_name.to_string();
        res
    }
    pub fn skeleton(&self,table_name: &str) -> Table {
        let mut res = table(table_name);
        for sid in self.int_store.get_ids() {
            res.int_store.insert(sid, store());
        }
        for sid in self.uint_store.get_ids() {
            res.uint_store.insert(sid, store());
        }
        for sid in self.float_store.get_ids() {
            res.float_store.insert(sid, store());
        }
        for sid in self.str_store.get_ids() {
            res.str_store.insert(sid, store());
        }
        res.col_name = self.col_name.clone();
        res
    }
    pub fn col_prefix(&self,prefix: &str) -> Table {
        let mut res = self.clone();
        res.col_name <<= op_set(|c| format!("{}{}",prefix,c));
        res
    }
    pub fn join_col(&self,ref_table: &Table) -> Table {
        let mut res = self.clone();
        for sid in ref_table.int_store.get_ids() {
            res.int_store.insert(self.get_max_sid() + sid, store());
        }
        for sid in ref_table.uint_store.get_ids() {
            res.uint_store.insert(self.get_max_sid() + sid, store());
        }
        for sid in ref_table.float_store.get_ids() {
            res.float_store.insert(self.get_max_sid() + sid, store());
        }
        for sid in ref_table.str_store.get_ids() {
            res.str_store.insert(self.get_max_sid() + sid, store());
        }
        for sid in ref_table.col_name.get_ids() {
            res.col_name.insert(self.get_max_sid() + sid, ref_table.col_name.select(sid).unwrap());
        }
        res
    }
    pub fn delete(self: &mut Self, id: usize) {
        self.id_store.delete(id);
        // for sid in self.int_store.get_ids() {
        //     let mut s = self.int_store.select(sid).unwrap();
        //     s.delete(id);
        //     self.int_store.update(sid, s);
        // }
        // for sid in self.uint_store.get_ids() {
        //     let mut s = self.uint_store.select(sid).unwrap();
        //     s.delete(id);
        //     self.uint_store.update(sid, s);
        // }
        // for sid in self.float_store.get_ids() {
        //     let mut s = self.float_store.select(sid).unwrap();
        //     s.delete(id);
        //     self.float_store.update(sid, s);
        // }
        // for sid in self.str_store.get_ids() {
        //     let mut s = self.str_store.select(sid).unwrap();
        //     s.delete(id);
        //     self.str_store.update(sid, s);
        // }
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
    pub fn get_col_names(&self) -> Store<String> {
        self.col_name.clone()
    }
    pub fn get_max_sid(&self) -> usize {
        self.get_col_names().get_max_id()
    }
    pub fn get_int_store(&self) -> Store<Store<i64>> {
        self.int_store.clone()
    }
    pub fn get_uint_store(&self) -> Store<Store<u64>> {
        self.uint_store.clone()
    }
    pub fn get_float_store(&self) -> Store<Store<f64>> {
        self.float_store.clone()
    }
    pub fn get_str_store(&self) -> Store<Store<String>> {
        self.str_store.clone()
    }
    pub fn get_id_store(&self) -> Store<()> {
        self.id_store.clone()
    }
}

impl Display for Table{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let store = self.view();
        let mut ids = store.get_ids();
        ids.sort();
        let mut texts = vec![];
        let col_texts: Vec<_> = self.get_col_names().get_values();
        let mut max_len: Vec<_> = col_texts.iter().map(|r| if r.len() < 5 {5} else {r.len()}).collect();
        for id in ids {
            let row = store.select(id).unwrap();
            let sids = self.get_col_names().get_ids();
            let row_texts: Vec<_> = sids.iter().cloned().map(|id| {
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

pub fn normize_value(table: &Table,sid: usize,value: TableAnyValue) -> Result<TableAnyValue,TableAnyValue> {
    if table.uint_store.get_ids().contains(&sid) {
        return match value.clone() {
            TableAnyValue::FloatValue(v) => Ok(UintValue(v as u64)),
            TableAnyValue::IntValue(v) => Ok(UintValue(v as u64)),
            TableAnyValue::UintValue(v) => Ok(UintValue(v as u64)),
            TableAnyValue::StringValue(s) => Ok(UintValue(s.parse::<u64>().or(Err(value))?))
        }
    }
    if table.int_store.get_ids().contains(&sid) {
        return match value.clone() {
            TableAnyValue::FloatValue(v) => Ok(IntValue(v as i64)),
            TableAnyValue::IntValue(v) => Ok(IntValue(v as i64)),
            TableAnyValue::UintValue(v) => Ok(IntValue(v as i64)),
            TableAnyValue::StringValue(s) => Ok(IntValue(s.parse::<i64>().or(Err(value))?))
        }
    }
    if table.float_store.get_ids().contains(&sid) {
        return match value.clone() {
            TableAnyValue::FloatValue(v) => Ok(FloatValue(v as f64)),
            TableAnyValue::IntValue(v) => Ok(FloatValue(v as f64)),
            TableAnyValue::UintValue(v) => Ok(FloatValue(v as f64)),
            TableAnyValue::StringValue(s) => Ok(FloatValue(s.parse::<f64>().or(Err(value))?))
        }
    }
    if table.str_store.get_ids().contains(&sid) {
        return match value.clone() {
            TableAnyValue::FloatValue(v) => Ok(StringValue(v.to_string())),
            TableAnyValue::IntValue(v) => Ok(StringValue(v.to_string())),
            TableAnyValue::UintValue(v) => Ok(StringValue(v.to_string())),
            TableAnyValue::StringValue(s) => Ok(StringValue(s))
        }
    }
    Err(value)
}

pub fn normize_values(table: &Table,values: Store<Store<TableAnyValue>>) -> Result<Store<Store<TableAnyValue>>,TableAnyValue> {
    let mut res: Store<Store<TableAnyValue>> = store();
    for id in values.get_ids() {
        let val = values.select(id).unwrap();
        let mut rval: Store<TableAnyValue> = store();
        for sid in table.col_name.get_ids() {
            if let Some(value) = val.select(sid) {
                rval |= (sid, normize_value(table, sid, value)?)
            }
        }
        res |= rval;
    }
    Ok(res)
}

impl BitOr<Store<()>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<()>) -> Self::Output {
        let mut res = self;
        for id in rhs.get_ids() {
            res.id_store = res.id_store | (id, ());
        }
        res
    }
}

impl BitOr<Store<Store<i64>>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<Store<i64>>) -> Self::Output {
        let mut res = self;
        let ids = res.get_col_names() & rhs.clone();
        for id in ids.get_ids() {
            res.int_store = res.int_store | (id, rhs.select(id).unwrap());
        }
        res
    }
}

impl BitOr<Store<Store<u64>>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<Store<u64>>) -> Self::Output {
        let mut res = self;
        let ids = res.get_col_names() & rhs.clone();
        for id in ids.get_ids() {
            res.uint_store = res.uint_store | (id, rhs.select(id).unwrap());
        }
        res
    }
}

impl BitOr<Store<Store<f64>>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<Store<f64>>) -> Self::Output {
        let mut res = self;
        let ids = res.get_col_names() & rhs.clone();
        for id in ids.get_ids() {
            res.float_store = res.float_store | (id, rhs.select(id).unwrap());
        }
        res
    }
}

impl BitOr<Store<Store<String>>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<Store<String>>) -> Self::Output {
        let mut res = self;
        let ids = res.get_col_names() & rhs.clone();
        for id in ids.get_ids() {
            res.str_store = res.str_store | (id, rhs.select(id).unwrap());
        }
        res
    }
}

impl BitOr<Store<String>> for Table {
    type Output = Table;
    fn bitor(self, rhs: Store<String>) -> Self::Output {
        let mut res = self;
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
        result.col_name = result.col_name | Some(name);
        result.int_store = result.int_store | (result.col_name.get_max_id(), store);
        result
    }
}

impl BitOr<(String, Store<u64>)> for Table {
    type Output = Table;
    fn bitor(self, rhs: (String, Store<u64>)) -> Self::Output {
        let (name, store) = rhs;
        let mut result = self;
        result.col_name = result.col_name | Some(name);
        result.uint_store = result.uint_store | (result.col_name.get_max_id(), store);
        result
    }
}

impl BitOr<(String, Store<f64>)> for Table {
    type Output = Table;
    fn bitor(self, rhs: (String, Store<f64>)) -> Self::Output {
        let (name, store) = rhs;
        let mut result = self;
        result.col_name = result.col_name | Some(name);
        result.float_store = result.float_store | (result.col_name.get_max_id(), store);
        result
    }
}

impl BitOr<(String, Store<String>)> for Table {
    type Output = Table;
    fn bitor(self, rhs: (String, Store<String>)) -> Self::Output {
        let (name, store) = rhs;
        let mut result = self;
        result.col_name = result.col_name | Some(name);
        result.str_store = result.str_store | (result.col_name.get_max_id(), store);
        result
    }
}

pub fn table(name: &str) -> Table {
    Table {
        table_name: name.to_string(),
        id_store: store(),
        int_store: store(),
        uint_store: store(),
        float_store: store(),
        str_store: store(),
        col_name: store(),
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
        self.id_store |= Some(());
        for index in 0..rhs.get_max_id() {
            let kv = rhs.select(index + 1).unwrap();
            let (name, value) = kv;
            match value {
                TableAnyValue::IntValue(v) => {
                    self.int_store <<= self.col_name.clone()
                        & op_where(|s| &s == &name)
                        & self.int_store.clone()
                        << op_set(|s| s | (self.id_store.get_max_id(), v.clone()));
                }
                TableAnyValue::UintValue(v) => {
                    self.uint_store <<= self.col_name.clone()
                        & op_where(|s| &s == &name)
                        & self.uint_store.clone()
                        << op_set(|s| s | (self.id_store.get_max_id(), v.clone()));
                }
                TableAnyValue::FloatValue(v) => {
                    self.float_store <<= self.col_name.clone()
                        & op_where(|s| &s == &name)
                        & self.float_store.clone()
                        << op_set(|s| s | (self.id_store.get_max_id(), v.clone()));
                }
                TableAnyValue::StringValue(v) => {
                    self.str_store <<= self.col_name.clone()
                        & op_where(|s| &s == &name)
                        & self.str_store.clone()
                        << op_set(|s| s | (self.id_store.get_max_id(), v.clone()));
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
        self.id_store |= Some(());
        for id in rhs.get_ids() {
            let value = rhs.select(id).unwrap();
            match value {
                TableAnyValue::IntValue(v) => {
                    let mut s = self.int_store.select(id).unwrap().clone();
                    s = s | (self.id_store.get_max_id(), v.clone());
                    self.int_store.update(id, s);
                }
                TableAnyValue::UintValue(v) => {
                    let mut s = self.uint_store.select(id).unwrap().clone();
                    s = s | (self.id_store.get_max_id(), v.clone());
                    self.uint_store.update(id, s);
                }
                TableAnyValue::FloatValue(v) => {
                    let mut s = self.float_store.select(id).unwrap().clone();
                    s = s | (self.id_store.get_max_id(), v.clone());
                    self.float_store.update(id, s);
                }
                TableAnyValue::StringValue(v) => {
                    let mut s = self.str_store.select(id).unwrap().clone();
                    s = s | (self.id_store.get_max_id(), v.clone());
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

impl ShlAssign<Store<Store<Option<TableAnyValue>>>> for Table {
    fn shl_assign(&mut self, rhs: Store<Store<Option<TableAnyValue>>>) {
        for id in rhs.get_ids() {
            let row = rhs.select(id).unwrap();
            for sid in row.get_ids() {
                let value = row.select(sid).unwrap();
                match value {
                    None => {
                        if let Some(mut s) = self.int_store.select(sid) {
                            s.delete(id);
                            self.int_store.update(sid, s);
                        }
                        if let Some(mut s) = self.uint_store.select(sid) {
                            s.delete(id);
                            self.uint_store.update(sid, s);
                        }
                        if let Some(mut s) = self.float_store.select(sid) {
                            s.delete(id);
                            self.float_store.update(sid, s);
                        }
                        if let Some(mut s) = self.str_store.select(sid) {
                            s.delete(id);
                            self.str_store.update(sid, s);
                        }
                    }
                    Some(value) => {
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
                    }
                }
            };
        }
    }
}
