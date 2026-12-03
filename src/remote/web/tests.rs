use crate::{DataBaseLike, col_float, col_int, col_str, remote::web::db::http_database, table};


#[tokio::test]
async fn it_works_01() {
  let db = http_database("http://[::1]:8001");
  db.link_start("[::1]:8001").await;

  let db2 = http_database("http://[::1]:8002");
  db2.link_start("[::1]:8002").await;
  db2.init("http://[::1]:8001").await;

  let t1 = table("test01") | col_float("test01") | col_int("test02") | col_str("test03");
  let t2 = table("test02") | col_float("test01") | col_int("test02") | col_str("test03");
  let t11 = table("test11") | col_float("test01") | col_int("test02") | col_str("test03");
  let t12 = table("test12") | col_float("test01") | col_int("test02") | col_str("test03");

  db.create_table(t1).await;
  db.create_table(t2).await;
  db2.create_table(t11).await;
  db2.create_table(t12).await;

  db.link_stop().await;
  db2.link_stop().await;
  // db.link_wait().await;
  // db2.link_wait().await;
  
  println!("db\n{}",db);
  println!("db2\n{}",db2);

  assert_eq!(format!("{:?}",db.select("test01").await),format!("{:?}",db2.select("test01").await));
  assert_eq!(format!("{:?}",db.select("test02").await),format!("{:?}",db2.select("test02").await));
  assert_eq!(format!("{:?}",db.select("test11").await),format!("{:?}",db2.select("test11").await));
  assert_eq!(format!("{:?}",db.select("test12").await),format!("{:?}",db2.select("test12").await));
}