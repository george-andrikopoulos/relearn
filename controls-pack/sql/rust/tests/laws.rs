use proptest::prelude::*;
use sql_controls::{Db, DbError, DbText, IdList, LockOrder, Migration, MigrationError};

const FIRST: Migration = Migration::Plain(
    "CREATE TABLE p (id INTEGER PRIMARY KEY, v INTEGER NOT NULL) STRICT;
     CREATE TABLE c (id INTEGER PRIMARY KEY, p INTEGER NOT NULL REFERENCES p (id) ON DELETE CASCADE) STRICT;
     CREATE INDEX c_p ON c (p);
     INSERT INTO p VALUES (1, 100); INSERT INTO c VALUES (1, 1), (2, 1);",
);
fn at(steps: &[Migration]) -> (tempfile::TempDir, Result<Db, MigrationError>) {
    let d = tempfile::tempdir().expect("a folder");
    let db = Db::open(&d.path().join("t.db"), steps);
    (d, db)
}
fn fresh() -> (tempfile::TempDir, Db) {
    let (d, db) = at(&[FIRST]);
    (d, db.expect("the first migration runs"))
}

#[test]
fn an_orphan_is_refused() {
    let (_d, mut db) = fresh();
    assert!(db.write(|w| w.write("INSERT INTO c (p) VALUES (?1)", [99])?.exactly(1)).is_err());
    db.write(|w| w.write("INSERT INTO c (p) VALUES (?1)", [1])?.exactly(1)).expect("a child of 1");
}
#[test]
fn a_table_that_is_not_strict_stops_the_start() {
    let (_d, db) = at(&[Migration::Plain("CREATE TABLE loose (n INTEGER)")]);
    assert!(matches!(db, Err(MigrationError::Db(DbError::NotStrict(t))) if t == "loose"));
}
#[test]
fn a_misspelt_column_in_double_quotes_is_refused() {
    let (_d, mut db) = fresh();
    assert!(db.read(|r| r.one::<String>("SELECT \"nosuch\"", [])).is_err());
}
#[test]
fn an_update_that_matched_nothing_is_an_error_and_is_rolled_back() {
    let (_d, mut db) = fresh();
    let r = db.write(|w| {
        w.write("UPDATE p SET v = 0 WHERE id = 1", [])?.exactly(1)?;
        w.write("UPDATE p SET v = 0 WHERE id = ?1", [7])?.exactly(1)
    });
    assert!(matches!(r, Err(DbError::Changed { wanted: 1, got: 0 })));
    assert_eq!(db.read(|r| r.one::<i64>("SELECT v FROM p", [])).expect("v"), 100);
}
#[test]
fn a_rebuild_keeps_the_children_and_one_that_loses_them_is_undone() {
    let good = Migration::Rebuild {
        sql: "CREATE TABLE n (id INTEGER PRIMARY KEY, v INTEGER NOT NULL UNIQUE) STRICT;
              INSERT INTO n (id, v) SELECT id, v FROM p; DROP TABLE p; ALTER TABLE n RENAME TO p;",
        may_change: &[],
    };
    let bad = Migration::Rebuild { sql: "DELETE FROM c;", may_change: &[] };
    let (_d, db) = at(&[FIRST, good]);
    assert_eq!(db.expect("rebuilt").read(|r| r.one::<i64>("SELECT count(*) FROM c", [])).expect("count"), 2);
    let (d, db) = at(&[FIRST, bad]);
    assert!(matches!(db, Err(MigrationError::RowsLost { step: 2, after: 0, .. })));
    let mut db = Db::open(&d.path().join("t.db"), &[FIRST]).expect("still at version 1");
    assert_eq!(db.read(|r| r.one::<i64>("SELECT count(*) FROM c", [])).expect("count"), 2);
}
#[test]
fn a_step_that_fails_halfway_leaves_nothing_and_a_newer_file_is_refused() {
    let half = Migration::Plain("CREATE TABLE a (x TEXT) STRICT; CREATE TABLE a (x TEXT) STRICT;");
    let whole = Migration::Plain("CREATE TABLE a (x TEXT) STRICT;");
    let (d, db) = at(&[FIRST, half]);
    assert!(db.is_err());
    let path = d.path().join("t.db");
    drop(Db::open(&path, &[FIRST, whole]).expect("the repaired step starts from nothing"));
    assert!(matches!(Db::open(&path, &[FIRST]), Err(MigrationError::Db(DbError::Newer { file: 2, known: 1 }))));
}
#[test]
fn eight_programs_starting_together_migrate_once() {
    let d = tempfile::tempdir().expect("a folder");
    let path = d.path().join("t.db");
    std::thread::scope(|s| {
        for h in (0..8).map(|_| s.spawn(|| Db::open(&path, &[FIRST]).map(drop))).collect::<Vec<_>>() {
            h.join().expect("no panic").expect("opens");
        }
    });
}
#[test]
#[should_panic(expected = "replace-is-a-delete")]
fn a_replace_is_refused() {
    let (_d, mut db) = fresh();
    db.write(|w| w.write("insert or\n replace INTO p VALUES (1, 2)", [])?.exactly(1)).expect("never");
}
#[test]
fn a_list_of_seventy_thousand_is_one_parameter() {
    let (_d, mut db) = fresh();
    let ids = IdList::new(&(0..70_000).collect::<Vec<_>>());
    let n: i64 = db.read(|r| r.one("SELECT count(*) FROM p WHERE id IN (SELECT value FROM json_each(?1))", [&ids])).expect("count");
    assert_eq!(n, 1);
    let none: i64 = db.read(|r| r.one("SELECT count(*) FROM p WHERE id IN (SELECT value FROM json_each(?1))", [IdList::new(&[])])).expect("count");
    assert_eq!(none, 0);
}
#[test]
fn a_sum_of_nothing_does_not_read_as_a_number() {
    let (_d, mut db) = fresh();
    assert!(db.read(|r| r.one::<i64>("SELECT sum(v) FROM p WHERE id = 9", [])).is_err());
    assert_eq!(db.read(|r| r.one::<Option<i64>>("SELECT sum(v) FROM p WHERE id = 9", [])).expect("null"), None);
}
#[test]
fn the_children_are_found_by_index() {
    let (_d, mut db) = fresh();
    let plan = db.read(|r| r.plan("SELECT id FROM c WHERE p = ?1", [1])).expect("plan");
    assert!(plan.iter().all(|l| !l.starts_with("SCAN")), "{plan:?}");
}
proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]
    /// Whatever the amounts and the order, what was taken and what is left add up, and it never goes below 0.
    #[test]
    fn concurrent_withdrawals_add_up(amounts in prop::collection::vec(1i64..30, 8)) {
        let (d, _db) = fresh();
        let path = d.path().join("t.db");
        let took: i64 = std::thread::scope(|s| {
            let all: Vec<_> = amounts.iter().map(|&a| { let path = &path; s.spawn(move || {
                let mut db = Db::open(path, &[FIRST]).expect("opens");
                (0..3).map(|_| {
                    let sql = "UPDATE p SET v = v - ?1 WHERE id = 1 AND v >= ?1";
                    a * i64::try_from(db.write(|w| Ok(w.write(sql, [a])?.count())).expect("writes")).expect("small")
                }).sum::<i64>()
            }) }).collect();
            all.into_iter().map(|h| h.join().expect("no panic")).sum()
        });
        let left: i64 = Db::open(&path, &[FIRST]).expect("opens").read(|r| r.one("SELECT v FROM p", [])).expect("v");
        prop_assert!(left >= 0);
        prop_assert_eq!(took + left, 100);
    }
}
proptest! {
    #[test]
    fn a_dbtext_never_holds_a_nul(s in "(\\PC|\0){0,20}") {
        prop_assert!(!DbText::cleaned(&s).as_str().contains('\0'));
        prop_assert_eq!(DbText::parse(s.clone()).is_ok(), !s.contains('\0'));
    }
    #[test]
    fn two_writers_with_the_same_ids_lock_in_the_same_order(ids in prop::collection::vec(any::<i64>(), 0..20)) {
        let back: Vec<_> = ids.iter().rev().copied().collect();
        prop_assert_eq!(LockOrder::new(ids), LockOrder::new(back));
    }
}
