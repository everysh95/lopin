use crate::{col_float, col_int, col_str, remote::db::remote_database, table};


#[tokio::test]
async fn it_works_01() {
  let mut db = remote_database();
  db.add_link("[::1]:11000");
  let _dbr = db.link_start("[::]:10000").await;

  let mut db2 = remote_database();
  db2.add_link("[::1]:10000");
  let _dbr2 = db2.link_start("[::]:11000").await;


  let t1 = table("test01") | col_float("test01") | col_int("test02") | col_str("test03");
  let t2 = table("test02") | col_float("test01") | col_int("test02") | col_str("test03");
  let t11 = table("test11") | col_float("test01") | col_int("test02") | col_str("test03");
  let t12 = table("test12") | col_float("test01") | col_int("test02") | col_str("test03");
  db.init().await;
  db2.init().await;
  db.create_table(t1).await;
  db.create_table(t2).await;
  db2.create_table(t11).await;
  db2.create_table(t12).await;


  // let _ = dbr.abort();
  // let _ = dbr2.abort();

  assert_eq!(format!("{:?}",db.select("test01").await),format!("{:?}",db2.select("test01").await));
  assert_eq!(format!("{:?}",db.select("test02").await),format!("{:?}",db2.select("test02").await));
  assert_eq!(format!("{:?}",db.select("test11").await),format!("{:?}",db2.select("test11").await));
  assert_eq!(format!("{:?}",db.select("test12").await),format!("{:?}",db2.select("test12").await));
}