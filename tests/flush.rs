use db_rs::{View, config::Config, views::hashmap::DbHashMap};

type Map = DbHashMap<String, u64>;

#[test]
fn the_full_flush_is_the_default() {
    assert!(!Config::default().plain_flush);
}

#[test]
fn both_flushes_reopen_with_their_writes() {
    for config in [Config::test(), Config::test().plain_flush()] {
        let mut db = Map::init(&config).unwrap();
        write(&mut db, "one", 1);
        db.snapshot().unwrap();
        write(&mut db, "two", 2);
        drop(db);

        let db = Map::init(&config).unwrap();
        assert_eq!(db.get("one"), Some(&1));
        assert_eq!(db.get("two"), Some(&2));
    }
}

fn write(db: &mut Map, key: &str, value: u64) {
    let tx = db.write_tx().unwrap();
    db.insert(key.into(), value).unwrap();
    tx.end_tx(db).unwrap();
}
