use std::{
    fs::{create_dir_all, read_dir, File},
    io::{Read, Write},
    ops::{Shl, ShlAssign, Shr},
    sync::Arc,
};

use serde::{Deserialize, Serialize};

use crate::{
    IDListLike, Store, StoreLike, Table, TableAnyValue::{self, FloatValue, IntValue, StringValue, UintValue}, json::{OpJsonLoad, OpJsonSave, json_load, json_save}, op_fn, store, table,
};

#[derive(Debug, Deserialize, Serialize)]
struct Helper {
    table_name: String,
    id_store: Store<()>,
    int_store: Store<Store<i64>>,
    uint_store: Store<Store<u64>>,
    float_store: Store<Store<f64>>,
    str_store: Store<Store<String>>,
    col_name: Store<String>,
}

pub fn to_json_value(v: TableAnyValue) -> serde_json::Value {
    match v {
        IntValue(v) => serde_json::Value::Number(v.into()),
        UintValue(v) => serde_json::Value::Number(v.into()),
        FloatValue(v) => serde_json::Value::Number(serde_json::Number::from_f64(v).unwrap()),
        StringValue(v) => serde_json::Value::String(v.clone()),
    }
}

pub fn json_value() -> Arc<dyn Fn(TableAnyValue) -> serde_json::Value> {
    op_fn(|v| to_json_value(v))
}

impl<'de> Deserialize<'de> for Table {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let kv = Helper::deserialize(deserializer)?;
        let t = table(&kv.table_name)
            | kv.col_name
            | kv.id_store
            | kv.int_store
            | kv.uint_store
            | kv.float_store
            | kv.str_store;
        Ok(t)
    }
}

impl Serialize for Table {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let kv: Helper = Helper {
            table_name: self.get_table_name(),
            id_store: self.get_id_store(),
            int_store: self.get_int_store(),
            uint_store: self.get_uint_store(),
            float_store: self.get_float_store(),
            str_store: self.get_str_store(),
            col_name: self.get_col_names(),
        };
        kv.serialize(serializer)
    }
}

impl Serialize for TableAnyValue {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            IntValue(v) => TAVHelper::IntValue(v.clone()).serialize(serializer),
            UintValue(v) => TAVHelper::UintValue(v.clone()).serialize(serializer),
            FloatValue(v) => TAVHelper::FloatValue(v.clone()).serialize(serializer),
            StringValue(v) => TAVHelper::StringValue(v.clone()).serialize(serializer),
        }
    }
}

#[derive(Deserialize, Serialize)]
enum TAVHelper {
    IntValue(i64),
    UintValue(u64),
    FloatValue(f64),
    StringValue(String),
}

impl<'de> Deserialize<'de> for TableAnyValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let kv = TAVHelper::deserialize(deserializer)?;
        match kv {
            TAVHelper::IntValue(v) => Ok(IntValue(v)),
            TAVHelper::UintValue(v) => Ok(UintValue(v)),
            TAVHelper::FloatValue(v) => Ok(FloatValue(v)),
            TAVHelper::StringValue(v) => Ok(StringValue(v)),
        }
    }
}
impl Shr<OpJsonSave> for Table {
    type Output = Table;
    fn shr(self, rhs: OpJsonSave) -> Self::Output {
        if let Ok(mut file) = File::create(rhs.path) {
            if let Ok(text) = serde_json::to_string(&self) {
                let _ = file.write(text.as_bytes());
            }
        }
        self
    }
}

impl Shl<OpJsonLoad> for Table {
    type Output = Table;
    fn shl(self, rhs: OpJsonLoad) -> Self::Output {
        if let Ok(mut file) = File::open(rhs.path) {
            let mut text = String::new();
            let _ = file.read_to_string(&mut text);
            let ps: Result<Table, _> = serde_json::from_str(&text);
            return match ps {
                Ok(s) => {
                    self | (s.get_col_names())
                        | (s.get_id_store())
                        | (s.get_int_store())
                        | (s.get_uint_store())
                        | (s.get_float_store())
                        | (s.get_str_store())
                }
                Err(_) => self,
            };
        }
        self
    }
}

pub struct OpJsonSaveDir {
    path: String,
}

pub fn json_save_dir(path: &str) -> OpJsonSaveDir {
    OpJsonSaveDir {
        path: path.to_string(),
    }
}

impl Shr<OpJsonSaveDir> for Table {
    type Output = Table;
    fn shr(self, rhs: OpJsonSaveDir) -> Self::Output {
        if create_dir_all(rhs.path.clone()).is_ok() {
            let tis = self.get_int_store();
            for sid in tis.get_ids() {
                let path = format!("{}/i-{}.json", rhs.path, sid);
                let _ = tis.select(sid).unwrap() >> json_save(&path);
            }
            let tus = self.get_uint_store();
            for sid in tus.get_ids() {
                let path = format!("{}/u-{}.json", rhs.path, sid);
                let _ = tus.select(sid).unwrap() >> json_save(&path);
            }
            let tfs = self.get_float_store();
            for sid in tfs.get_ids() {
                let path = format!("{}/f-{}.json", rhs.path, sid);
                let _ = tfs.select(sid).unwrap() >> json_save(&path);
            }
            let tss = self.get_str_store();
            for sid in tss.get_ids() {
                let path = format!("{}/s-{}.json", rhs.path, sid);
                let _ = tss.select(sid).unwrap() >> json_save(&path);
            }
            {
                let path = format!("{}/_names.json", rhs.path);
                let _ = (self.get_col_names()) >> json_save(&path);
            }
            {
                let path = format!("{}/_ids.json", rhs.path);
                let _ = (self.get_id_store()) >> json_save(&path);
            }
        }
        self
    }
}

pub struct OpJsonLoadDir {
    path: String,
}

pub fn json_load_dir(path: &str) -> OpJsonLoadDir {
    OpJsonLoadDir {
        path: path.to_string(),
    }
}

impl ShlAssign<OpJsonLoadDir> for Table {
    fn shl_assign(&mut self, rhs: OpJsonLoadDir) {
        if let Ok(dir) = read_dir(rhs.path.clone()) {
            for rde in dir {
                if let Ok(de) = rde {
                    let path = de.path();
                    if path.is_file() {
                        let file_name = path.file_stem().unwrap().to_str().unwrap();
                        if file_name.starts_with("_names") {
                            let saved_store: Store<String> =
                                store() << json_load(path.to_str().unwrap());
                            *self = self.clone() | saved_store;
                        }
                        if file_name.starts_with("_ids") {
                            let saved_store: Store<()> =
                                store() << json_load(path.to_str().unwrap());
                            *self = self.clone() | saved_store;
                        }
                    }
                }
            }
        }
        if let Ok(dir) = read_dir(rhs.path.clone()) {
            for rde in dir {
                if let Ok(de) = rde {
                    let path = de.path();
                    if path.is_file() {
                        let file_name = path.file_stem().unwrap().to_str().unwrap();
                        if file_name.starts_with("i") {
                            let sid: usize = file_name.split_at(2).1.parse().unwrap();
                            let saved_store: Store<i64> =
                                store() << json_load(path.to_str().unwrap());
                            *self = self.clone() | (store() | (sid, saved_store));
                        }
                        if file_name.starts_with("u") {
                            let sid: usize = file_name.split_at(2).1.parse().unwrap();
                            let saved_store: Store<u64> =
                                store() << json_load(path.to_str().unwrap());
                            *self = self.clone() | (store() | (sid, saved_store));
                        }
                        if file_name.starts_with("f") {
                            let sid: usize = file_name.split_at(2).1.parse().unwrap();
                            let saved_store: Store<f64> =
                                store() << json_load(path.to_str().unwrap());
                            *self = self.clone() | (store() | (sid, saved_store));
                        }
                        if file_name.starts_with("s") {
                            let sid: usize = file_name.split_at(2).1.parse().unwrap();
                            let saved_store: Store<String> =
                                store() << json_load(path.to_str().unwrap());
                            *self = self.clone() | (store() | (sid, saved_store));
                        }
                    }
                }
            }
        }
    }
}

impl Shl<OpJsonLoadDir> for Table {
    type Output = Table;
    fn shl(self, rhs: OpJsonLoadDir) -> Self::Output {
        let mut res = self.clone();
        res <<= rhs;
        res
    }
}
