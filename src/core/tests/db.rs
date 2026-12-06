use serde_json::to_string;

use crate::core::db::database;

use super::*;

#[tokio::test]
async fn it_works_01() {
  let t1 = table("test") | col_float("test01") | col_int("test02") | col_str("test03");
  let t2 = table("test2") | col_float("test01") | col_int("test02") | col_str("test03");
  let db = database();
  db.create_table(t1).await.unwrap();
  db.create_table(t2).await.unwrap();
  let mut tx = db.select_table("test").await.unwrap().view();
  tx |= store() | 15.0f64 | 17i64 | "32";
  let mut tx2 = db.select_table("test2").await.unwrap().view();
  tx2 |= store() | 16.0f64 | 18i64 | "32";
  db.insert("test",tx).await.unwrap();
  db.insert("test2",tx2).await.unwrap();
  let rtx = db.select_table("test").await.unwrap();
  let rtx2 = db.select_table("test2").await.unwrap();
  assert_ne!(to_string(&rtx).unwrap(),to_string(&rtx2).unwrap());
}

#[tokio::test]
async fn it_works_02() {
  let t1 = table("test") | col_float("test01") | col_int("test02") | col_str("test03");
  let t2 = table("test2") | col_float("test01") | col_int("test02") | col_str("test03");
  let db = database();
  db.create_table(t1).await.unwrap();
  db.create_table(t2).await.unwrap();
  let mut tx = db.select_table("test").await.unwrap().view();
  tx |= store() | 15.0f64 | 17i64 | "32";
  let mut tx2 = db.select_table("test2").await.unwrap().view();
  tx2 |= store() | 16.0f64 | 18i64 | "32";
  let tx2_all = tx2.clone() & tx2.clone();
  db.insert("test",tx).await.unwrap();
  db.insert("test2",tx2).await.unwrap();
  db.dalete("test2", tx2_all).await.unwrap();
  let rtx = db.select_table("test").await.unwrap();
  let rtx2 = db.select_table("test2").await.unwrap();
  assert_ne!(to_string(&rtx).unwrap(),to_string(&rtx2).unwrap());
}
