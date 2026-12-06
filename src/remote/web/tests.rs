use crate::{DataBaseLike, col_float, col_int, col_str, remote::web::db::http_database, table};


#[tokio::test]
async fn it_works_01() {
  let db = http_database();
  db.dummy_link().await;

  let t1 = table("test01") | col_float("test01") | col_int("test02") | col_str("test03");
  let t2 = table("test02") | col_float("test01") | col_int("test02") | col_str("test03");

  db.create_table(t1).await.unwrap();
  db.create_table(t2).await.unwrap();

  db.link_stop().await.unwrap();
}

#[tokio::test]
async fn it_works_02() {
  let db = http_database();
  db.link_start("[::]:8001").await.unwrap();

  let t1 = table("test01") | col_float("test01") | col_int("test02") | col_str("test03");
  let t2 = table("test02") | col_float("test01") | col_int("test02") | col_str("test03");
  db.create_table(t1).await.unwrap();
  db.create_table(t2).await.unwrap();

  let db2 = http_database();
  db2.init("http://[::1]:8001").await.unwrap();

  let t11 = table("test11") | col_float("test01") | col_int("test02") | col_str("test03");
  let t12 = table("test12") | col_float("test01") | col_int("test02") | col_str("test03");

  db2.create_table(t11).await.unwrap();
  db2.create_table(t12).await.unwrap();


  let t21 = table("test21") | col_float("test01") | col_int("test02") | col_str("test03");
  let t22 = table("test22") | col_float("test01") | col_int("test02") | col_str("test03");
  db.create_table(t21).await.unwrap();
  db.create_table(t22).await.unwrap();

  db2.link_stop().await.unwrap();
  db.link_stop().await.unwrap();
  
  assert_eq!(format!("{:?}",db.select_table("test01").await.unwrap()),format!("{:?}",db2.select_table("test01").await.unwrap()));
  assert_eq!(format!("{:?}",db.select_table("test02").await.unwrap()),format!("{:?}",db2.select_table("test02").await.unwrap()));
  assert_eq!(format!("{:?}",db.select_table("test11").await.unwrap()),format!("{:?}",db2.select_table("test11").await.unwrap()));
  assert_eq!(format!("{:?}",db.select_table("test12").await.unwrap()),format!("{:?}",db2.select_table("test12").await.unwrap()));
  assert_eq!(format!("{:?}",db.select_table("test21").await.unwrap()),format!("{:?}",db2.select_table("test21").await.unwrap()));
  assert_eq!(format!("{:?}",db.select_table("test22").await.unwrap()),format!("{:?}",db2.select_table("test22").await.unwrap()));
}

#[tokio::test]
async fn it_works_03() {
  let db = http_database();
  db.link_start("[::]:8002").await.unwrap();

  let db2 = http_database();
  db2.init("http://[::1]:8002").await.unwrap();

  let db3 = http_database();
  db3.init("http://[::1]:8002").await.unwrap();

  let t11 = table("test11") | col_float("test01") | col_int("test02") | col_str("test03");
  let t12 = table("test12") | col_float("test01") | col_int("test02") | col_str("test03");

  db2.create_table(t11).await.unwrap();
  db2.create_table(t12).await.unwrap();

  let t21 = table("test21") | col_float("test01") | col_int("test02") | col_str("test03");
  let t22 = table("test22") | col_float("test01") | col_int("test02") | col_str("test03");
  db.create_table(t21).await.unwrap();
  db.create_table(t22).await.unwrap();

  db2.link_stop().await.unwrap();
  db.link_stop().await.unwrap();

  assert_eq!(format!("{:?}",db.select_table("test11").await.unwrap()),format!("{:?}",db2.select_table("test11").await.unwrap()));
  assert_eq!(format!("{:?}",db.select_table("test12").await.unwrap()),format!("{:?}",db2.select_table("test12").await.unwrap()));
  assert_eq!(format!("{:?}",db.select_table("test21").await.unwrap()),format!("{:?}",db2.select_table("test21").await.unwrap()));
  // assert_eq!(format!("{:?}",db.select_table("test22").await.unwrap()),format!("{:?}",db2.select_table("test22").await.unwrap()));
  assert_eq!(format!("{:?}",db3.select_table("test11").await.unwrap()),format!("{:?}",db2.select_table("test11").await.unwrap()));
  assert_eq!(format!("{:?}",db3.select_table("test12").await.unwrap()),format!("{:?}",db2.select_table("test12").await.unwrap()));
  assert_eq!(format!("{:?}",db3.select_table("test21").await.unwrap()),format!("{:?}",db2.select_table("test21").await.unwrap()));
  // assert_eq!(format!("{:?}",db3.select_table("test22").await.unwrap()),format!("{:?}",db2.select_table("test22").await.unwrap()));
  assert_eq!(format!("{:?}",db3.select_table("test11").await.unwrap()),format!("{:?}",db.select_table("test11").await.unwrap()));
  assert_eq!(format!("{:?}",db3.select_table("test12").await.unwrap()),format!("{:?}",db.select_table("test12").await.unwrap()));
  assert_eq!(format!("{:?}",db3.select_table("test21").await.unwrap()),format!("{:?}",db.select_table("test21").await.unwrap()));
  // assert_eq!(format!("{:?}",db3.select_table("test22").await.unwrap()),format!("{:?}",db.select_table("test22").await.unwrap()));
}