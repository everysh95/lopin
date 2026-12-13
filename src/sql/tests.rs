use crate::{database, db::run_sql, remote::{http_database, socket::db::remote_database, ws::ws_database}};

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
async fn it_works_11() {
    let db = database();
    let _result = run_sql(&db,
        "
            create table test01 (
                col01 integer,
                col02 text,
                col03 float,
                col04 boolean
            );
            create table test11 (
                col11 integer,
                col12 text,
                col13 float,
                col14 boolean
            );
            insert into test01 values (0,'',0.0,false);
            insert into test11 values (0,'',0.0,false);
            update test01 set col01 = 1;
            update test11 set col11 = 1;
            select t01.*,t10.col11 from test01 as t01 join test11 as t10 on t01.col01=t10.col11 where col01 = 1;
        ",
    ).await.unwrap();
}

#[tokio::test]
async fn it_works_12() {
    let db = database();
    let _result = run_sql(&db,
        "
            select 1;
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
    let db = ws_database();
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
    let db = ws_database();
    db.link_start("[::1]:8004").await.unwrap();
    let db2 = ws_database();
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
    let db = ws_database();
    db.link_start("[::1]:8005").await.unwrap();
    let db2 = ws_database();
    db2.add_link("http://[::1]:8005").await.unwrap();
    let db3 = ws_database();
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
    let db = ws_database();
    db.link_start("[::1]:8006").await.unwrap();
    let db2 = ws_database();
    db2.add_link("http://[::1]:8006").await.unwrap();
    let db3 = ws_database();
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
            select test01.col02 from test01 where col01 = 1;
            select t.col02 from test01 as t where t.col01 = 1;
            delete from test01;
        ",
    ).await.unwrap();
    let result2 = run_sql(
        &db3,
        "
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
    // println!("r2\n{}",result2);
    assert_ne!(format!("{}",result),format!("{}",result2))
}


#[tokio::test]
async fn it_works_07() {
    let db = http_database();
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
async fn it_works_08() {
    let db = http_database();
    db.link_start("[::1]:8007").await.unwrap();
    let db2 = http_database();
    db2.init("http://[::1]:8007").await.unwrap();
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
async fn it_works_09() {
    let db = http_database();
    db.link_start("[::1]:8008").await.unwrap();
    let db2 = http_database();
    db2.init("http://[::1]:8008").await.unwrap();
    let db3 = http_database();
    db3.init("http://[::1]:8008").await.unwrap();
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
async fn it_works_10() {
    let db = http_database();
    db.link_start("[::1]:8009").await.unwrap();
    let db2 = http_database();
    db2.init("http://[::1]:8009").await.unwrap();
    let db3 = http_database();
    db3.init("http://[::1]:8009").await.unwrap();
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
            select test01.col02 from test01 where col01 = 1;
            select t.col02 from test01 as t where t.col01 = 1;
            delete from test01;
        ",
    ).await.unwrap();
    let result2 = run_sql(
        &db3,
        "
            select * from test01 where col01 = 1;
        ",
    ).await.unwrap();
    // println!("r2\n{}",result2);
    assert_ne!(format!("{}",result),format!("{}",result2))
}

