use serde_json::to_string;

use crate::database;

#[tokio::test]
async fn it_works_01() {
    let mut db = database();
    let result = db.sql(
        "
            create table test01 (
                col01 integer,
                col02 text,
                col03 float
            );
            insert into test01 values (0,'',0.0);
            update test01 set col01 = 1;
            select * from test01 where col01 = 1;
        ",
    ).await;
    println!("{}",to_string(&result).unwrap());
}
