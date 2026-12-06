use super::*;

#[test]
fn it_works_01() {
    let mut s1: Store<String> = store();
    let mut s2: Store<String> = store();
    s1 |= Some(String::from("test01"));
    s1 |= Some(String::from("test02"));
    s1 |= Some(String::from("test03"));

    s2 |= Some(String::from("test01-02"));
    s2 |= Some(String::from("test02-02"));
    s2 |= Some(String::from("test03-02"));

    let s3 = s1.clone() & op_where(|x| x == "test02") & s2.clone()
        << op_set(|_v| String::from("testtest"))
        >> s2.clone();
    assert_eq!(s3.select(2), Some(String::from("testtest")));
}

#[test]
fn it_works_02() {
    let mut s1: Store<String> = store();
    let mut s2: Store<String> = store();
    s1 |= Some(String::from("test01"));
    s1 |= Some(String::from("test02"));
    s1 |= Some(String::from("test03"));

    s2 |= Some(String::from("test01-02"));
    s2 |= Some(String::from("test02-02"));
    s2 |= Some(String::from("test03-02"));

    for (r1, r2) in s1.get_values().iter().zip(s2.get_values().iter()) {
        assert_ne!(r1, r2);
    }
}

#[test]
fn it_works_03() {
    let mut s1: Store<String> = store();
    let mut s2: Store<String> = store();
    s1 |= Some(String::from("test01"));
    s1 |= Some(String::from("test02"));
    s1 |= Some(String::from("test03"));

    s2 |= Some(String::from("test01-02"));
    s2 |= Some(String::from("test02-02"));
    s2 |= Some(String::from("test03-02"));

    s2 <<= s1.clone() & op_where(|x| x == "test02") & s2.clone()
        << op_set(|_v| String::from("testtest"));
    assert_eq!(s2.select(1), Some(String::from("test01-02")));
    assert_eq!(s2.select(2), Some(String::from("testtest")));
    assert_eq!(s2.select(3), Some(String::from("test03-02")));
}

#[test]
fn it_works_04() {
    let mut s1: Store<String> = store();
    let mut s2: Store<String> = store();
    s1 |= Some(String::from("test01"));
    s1 |= Some(String::from("test02"));
    s1 |= Some(String::from("test03"));

    s2 |= Some(String::from("test01-02"));
    s2 |= Some(String::from("test02-02"));
    s2 |= Some(String::from("test03-02"));

    s2 <<= op_set(|_v| String::from("testtest"));
    assert_eq!(s2.select(1), Some(String::from("testtest")));
    assert_eq!(s2.select(2), Some(String::from("testtest")));
    assert_eq!(s2.select(3), Some(String::from("testtest")));
}

#[test]
fn it_works_05() {
    let s2: Store<String> = store()
        | Some("test01-02".to_string())
        | Some("test02-02".to_string())
        | Some("test03-02".to_string());

    assert_eq!(s2.select(1), Some(String::from("test01-02")));
    assert_eq!(s2.select(2), Some(String::from("test02-02")));
    assert_eq!(s2.select(3), Some(String::from("test03-02")));
}

#[test]
fn it_works_06() {
    let s1: Store<usize> = store()
      | (1,10)
      | (2,20)
      | (3,2);

    assert_eq!((!s1.clone()).select(10), Some(1));
    assert_eq!((!s1.clone()).select(1), None);
    assert_eq!((!s1.clone()).select(20), Some(2));
    assert_eq!((!s1.clone()).select(2), Some(3));
}


#[test]
fn it_works_07() {
    let mut s2: Store<String> = store()
        | Some("test01-02".to_string())
        | Some("test02-02".to_string())
        | Some("test03-02".to_string());
    
    s2.delete(3);

    assert_eq!(s2.select(1), Some(String::from("test01-02")));
    assert_eq!(s2.select(2), Some(String::from("test02-02")));
    assert_eq!(s2.select(3), None);
}
