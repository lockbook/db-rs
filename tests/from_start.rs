use db_rs::{
    View,
    config::Config,
    errors::{Error, Result},
    log::Log,
    views::hashmap::DbHashMap,
};

type Map = DbHashMap<String, u64>;

#[derive(Default)]
struct Journal {
    transactions: Vec<u64>,
    log: Option<Log>,
}

impl View for Journal {
    fn log(&self) -> &Log {
        self.log.as_ref().unwrap()
    }

    fn log_mut(&mut self) -> &mut Log {
        self.log.as_mut().unwrap()
    }

    fn set_log(&mut self, log: Log) {
        self.log = Some(log);
    }

    fn last_modified(&self) -> u64 {
        self.transactions.last().copied().unwrap_or(0)
    }

    fn handle_events(&mut self, seq_no: u64, _events: &[u8]) -> Result<()> {
        self.transactions.push(seq_no);
        Ok(())
    }

    fn take_pending(&mut self, _seq_no: u64) -> Vec<u8> {
        vec![]
    }

    fn generate_snapshot(&mut self) -> Result<Vec<u8>> {
        Err(Error::ReadOnly)
    }
}

#[test]
fn from_start_replays_every_transaction_across_snapshots() {
    let config = Config::test();
    let mut db = Map::init(&config).unwrap();
    let first = write(&mut db, "a", 1);
    db.snapshot().unwrap();
    let second = write(&mut db, "b", 2);
    let third = write(&mut db, "a", 3);
    db.snapshot().unwrap();
    let fourth = write(&mut db, "c", 4);

    let journal = Journal::init(&reader(&config).from_start()).unwrap();
    assert_eq!(journal.transactions, [first, second, third, fourth]);

    let latest = Journal::init(&reader(&config)).unwrap();
    assert_eq!(latest.transactions, [third, fourth]);
}

#[test]
fn from_start_builds_the_same_view() {
    let config = Config::test();
    let mut db = Map::init(&config).unwrap();
    write(&mut db, "a", 1);
    db.snapshot().unwrap();
    write(&mut db, "b", 2);
    db.snapshot().unwrap();
    let last = write(&mut db, "a", 3);

    let replayed = Map::init(&reader(&config).from_start()).unwrap();
    assert_eq!(replayed.get("a"), Some(&3));
    assert_eq!(replayed.get("b"), Some(&2));
    assert_eq!(replayed.last_modified(), last);
}

#[test]
fn from_start_writer_appends_to_the_latest_log() {
    let config = Config::test();
    let mut db = Map::init(&config).unwrap();
    write(&mut db, "a", 1);
    db.snapshot().unwrap();
    drop(db);

    let from_start = Config::default()
        .log_location(config.log_location.clone())
        .from_start();
    let mut replayed = Map::init(&from_start).unwrap();
    write(&mut replayed, "b", 2);
    drop(replayed);

    let reopened = Map::init(&config).unwrap();
    assert_eq!(reopened.get("a"), Some(&1));
    assert_eq!(reopened.get("b"), Some(&2));
}

fn reader(config: &Config) -> Config {
    Config::default()
        .log_location(config.log_location.clone())
        .read_only()
}

fn write(db: &mut Map, key: &str, value: u64) -> u64 {
    let tx = db.write_tx().unwrap();
    db.insert(key.into(), value).unwrap();
    tx.end_tx(db).unwrap()
}
