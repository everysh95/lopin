use crate::{DataBaseLike, col_float, col_int, col_str, remote::socket::db::remote_database, table};


#[tokio::test]
async fn it_works_01() {
  let db = remote_database();
  db.link_start("[::]:10000").await;

  let db2 = remote_database();
  db2.link_start("[::]:11000").await;
  db2.init("[::1]:10000").await.unwrap();

  let t1 = table("test01") | col_float("test01") | col_int("test02") | col_str("test03");
  let t2 = table("test02") | col_float("test01") | col_int("test02") | col_str("test03");
  let t11 = table("test11") | col_float("test01") | col_int("test02") | col_str("test03");
  let t12 = table("test12") | col_float("test01") | col_int("test02") | col_str("test03");

  db.create_table(t1).await.unwrap();
  db.create_table(t2).await.unwrap();
  db2.create_table(t11).await.unwrap();
  db2.create_table(t12).await.unwrap();

  db.link_stop().await;
  db2.link_stop().await;

  assert_eq!(format!("{:?}",db.select_table("test01").await),format!("{:?}",db2.select_table("test01").await));
  assert_eq!(format!("{:?}",db.select_table("test02").await),format!("{:?}",db2.select_table("test02").await));
  assert_eq!(format!("{:?}",db.select_table("test11").await),format!("{:?}",db2.select_table("test11").await));
  assert_eq!(format!("{:?}",db.select_table("test12").await),format!("{:?}",db2.select_table("test12").await));
}