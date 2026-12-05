use crate::{database, db::run_sql, remote::{db::remote_database, web::db::http_database}};

#[tokio::test]
async fn it_works_01() {
    let db = database();
    let result = run_sql(&db,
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
    println!("{}",result);
}

#[tokio::test]
async fn it_works_02() {
    let db = remote_database();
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
    println!("{}",result);
}

#[tokio::test]
async fn it_works_03() {
    let db = http_database();
    db.dummy_link().await;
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
    println!("{}",result);
}
