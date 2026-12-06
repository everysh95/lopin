use crate::{database, db::run_sql, remote::{db::remote_database, web::db::http_database}};

#[tokio::test]
async fn it_works_01() {
    let db = database();
    let _result = run_sql(&db,
        "
            create table test01 (
                col01 integer,
                col02 text,
                col03 float,
                col04 boolean
            );
            insert into test01 values (0,'',0.0,false);
            update test01 set col01 = 1;
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
}

#[tokio::test]
async fn it_works_02() {
    let db = remote_database();
    let _result = run_sql(
        &db,
        "
            create table test01 (
                col01 integer,
                col02 text,
                col03 float,
                col04 boolean
            );
            insert into test01 values (0,'',0.0,false);
            update test01 set col01 = 1;
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
}

#[tokio::test]
async fn it_works_03() {
    let db = http_database();
    db.dummy_link().await;
    let _result = run_sql(
        &db,
        "
            create table test01 (
                col01 integer,
                col02 text,
                col03 float,
                col04 boolean
            );
            insert into test01 values (0,'',0.0,false);
            update test01 set col01 = 1;
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
}

#[tokio::test]
async fn it_works_04() {
    let db = http_database();
    db.link_start("[::1]:8004").await.unwrap();
    let db2 = http_database();
    db2.add_link("http://[::1]:8004").await.unwrap();
    let result = run_sql(
        &db,
        "
            create table test01 (
                col01 integer,
                col02 text,
                col03 float,
                col04 boolean
            );
            insert into test01 values (0,'',0.0,false);
            update test01 set col01 = 1;
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_secs_f32(0.5)).await;
    let result2 = run_sql(
        &db2,
        "
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
    assert_eq!(format!("{}",result),format!("{}",result2))
}
#[tokio::test]
async fn it_works_05() {
    let db = http_database();
    db.link_start("[::1]:8005").await.unwrap();
    let db2 = http_database();
    db2.add_link("http://[::1]:8005").await.unwrap();
    let db3 = http_database();
    db3.add_link("http://[::1]:8005").await.unwrap();
    let result = run_sql(
        &db2,
        "
            create table test01 (
                col01 integer,
                col02 text,
                col03 float,
                col04 boolean
            );
            insert into test01 values (0,'',0.0,false);
            update test01 set col01 = 1;
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
    let result2 = run_sql(
        &db3,
        "
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
    assert_eq!(format!("{}",result),format!("{}",result2))
}


#[tokio::test]
async fn it_works_06() {
    let db = http_database();
    db.link_start("[::1]:8006").await.unwrap();
    let db2 = http_database();
    db2.add_link("http://[::1]:8006").await.unwrap();
    let db3 = http_database();
    db3.add_link("http://[::1]:8006").await.unwrap();
    let result = run_sql(
        &db2,
        "
            create table test01 (
                col01 integer,
                col02 text,
                col03 float,
                col04 boolean
            );
            insert into test01 values (0,'',0.0,false);
            update test01 set col01 = 1;
            select * from test01 where col01 = 1;
            delete from test01;
        ",
    ).await.unwrap();
    let result2 = run_sql(
        &db3,
        "
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
    assert_ne!(format!("{}",result),format!("{}",result2))
}

