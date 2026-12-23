//! One way in to a SQLite file. Copy it; the names say which relearn rule each part holds.
#![allow(clippy::disallowed_methods, reason = "this is the one file that may open a connection")]
use rusqlite::types::{FromSql, ToSql, ToSqlOutput};
use rusqlite::{Connection, ErrorCode, Params, Transaction, TransactionBehavior, config::DbConfig};
use std::{path::Path, time::Duration};

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("this build of SQLite does not enforce foreign keys")]
    ForeignKeysOff,
    #[error("table {0} is not STRICT")]
    NotStrict(String),
    #[error("{0} rows point at a parent that is not there")]
    Orphans(i64),
    #[error("the write should have changed {wanted} rows and changed {got}")]
    Changed { wanted: usize, got: usize },
    #[error("the file has version {file} and this program knows {known}")]
    Newer { file: u32, known: u32 },
}

/// The connection is private: no caller can reach a deferred transaction or switch a pragma off.
#[derive(Debug)]
pub struct Db(Connection);

/// Rows changed by a write. Dropping it does not compile under `deny(unused_must_use)`.
#[must_use = "an UPDATE that matched nothing succeeds: call exactly()"]
#[derive(Debug)]
pub struct Changed(usize);

impl Changed {
    pub fn exactly(self, wanted: usize) -> Result<(), DbError> {
        if self.0 == wanted { Ok(()) } else { Err(DbError::Changed { wanted, got: self.0 }) }
    }
    #[must_use]
    pub fn count(self) -> usize {
        self.0
    }
}

/// Only a write transaction has `write`. Both are made only by `Db`.
pub struct Write<'c>(Transaction<'c>);
pub struct Read<'c>(Transaction<'c>);

/// SQL that is part of this program. `format!` gives a `String`, which does not fit.
pub type Sql = &'static str;

/// A list of ids as one parameter: `WHERE id IN (SELECT value FROM json_each(?1))`. Any length.
#[derive(Debug, Clone)]
pub struct IdList(String);

impl IdList {
    #[must_use]
    pub fn new(ids: &[i64]) -> Self {
        Self(serde_json::json!(ids).to_string())
    }
}
impl ToSql for IdList {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

/// `INSERT OR REPLACE` cannot be written with this: every statement goes through `checked`.
fn checked(sql: Sql) -> Sql {
    let words: Vec<_> = sql.split_ascii_whitespace().take(3).map(str::to_ascii_uppercase).collect();
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    let replaces = matches!(words[..], ["INSERT", "OR", "REPLACE" | "IGNORE"] | ["REPLACE", ..]);
    assert!(!replaces, "R:replace-is-a-delete: write ON CONFLICT (key) DO UPDATE");
    sql
}

/// What one step of the schema may do. A rebuild runs with foreign keys off, and counts every table around it.
#[derive(Debug, Clone, Copy)]
pub enum Migration {
    Plain(Sql),
    /// The tables whose number of rows this step may change; every other one must keep its count.
    Rebuild { sql: Sql, may_change: &'static [&'static str] },
}

#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("step {step} changed the rows of {table} from {before} to {after}")]
    RowsLost { step: u32, table: String, before: i64, after: i64 },
}
impl From<rusqlite::Error> for MigrationError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Db(e.into())
    }
}

impl Db {
    /// Opens, configures, reads the settings back, and brings the schema up to the last migration.
    pub fn open(path: &Path, migrations: &[Migration]) -> Result<Self, MigrationError> {
        let mut c = Connection::open(path)?;
        c.busy_timeout(Duration::from_secs(5))?;
        c.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, false)?;
        c.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, false)?;
        migrate(&mut c, migrations)?;
        c.pragma_update(None, "foreign_keys", true)?;
        if !c.pragma_query_value(None, "foreign_keys", |r| r.get(0))? {
            return Err(DbError::ForeignKeysOff.into());
        }
        let loose = "SELECT name FROM pragma_table_list WHERE schema = 'main' AND type = 'table'
                     AND strict = 0 AND name NOT LIKE 'sqlite_%' LIMIT 1";
        match c.query_row(loose, [], |r| r.get(0)) {
            Ok(table) => Err(DbError::NotStrict(table).into()),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(Self(c)),
            Err(e) => Err(e.into()),
        }
    }

    /// Runs the whole of `work` again when SQLite says busy, reads included: what it decided on is stale.
    pub fn write<T>(&mut self, mut work: impl FnMut(&Write<'_>) -> Result<T, DbError>) -> Result<T, DbError> {
        let mut tries = 0;
        loop {
            let tx = Write(self.0.transaction_with_behavior(TransactionBehavior::Immediate)?);
            let done = work(&tx).and_then(|value| Ok(tx.0.commit().map(|()| value)?));
            match done {
                Err(DbError::Sqlite(e)) if e.sqlite_error_code() == Some(ErrorCode::DatabaseBusy) && tries < 5 => tries += 1,
                other => return other,
            }
        }
    }

    pub fn read<T>(&mut self, work: impl FnOnce(&Read<'_>) -> Result<T, DbError>) -> Result<T, DbError> {
        work(&Read(self.0.transaction_with_behavior(TransactionBehavior::Deferred)?))
    }
}

impl Write<'_> {
    pub fn write(&self, sql: Sql, params: impl Params) -> Result<Changed, DbError> {
        Ok(Changed(self.0.execute(checked(sql), params)?))
    }
    pub fn one<T: FromSql>(&self, sql: Sql, params: impl Params) -> Result<T, DbError> {
        Ok(self.0.query_row(sql, params, |r| r.get(0))?)
    }
}
impl Read<'_> {
    pub fn one<T: FromSql>(&self, sql: Sql, params: impl Params) -> Result<T, DbError> {
        Ok(self.0.query_row(sql, params, |r| r.get(0))?)
    }
    /// The plan of a named query, for a test that fails on SCAN.
    pub fn plan(&self, sql: Sql, params: impl Params) -> Result<Vec<String>, DbError> {
        let mut stmt = self.0.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
        let rows = stmt.query_map(params, |r| r.get(3))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

fn counts(c: &Connection) -> rusqlite::Result<Vec<(String, i64)>> {
    let sql = "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name";
    let names = c.prepare(sql)?.query_map([], |r| r.get(0))?.collect::<Result<Vec<String>, _>>()?;
    names
        .into_iter()
        .map(|n| {
            let count = c.query_row(&format!("SELECT count(*) FROM \"{}\"", n.replace('"', "\"\"")), [], |r| r.get(0))?;
            Ok((n, count))
        })
        .collect()
}

/// One transaction for each step and its version, so a step is done or not begun.
fn migrate(c: &mut Connection, steps: &[Migration]) -> Result<(), MigrationError> {
    c.pragma_update(None, "foreign_keys", false)?;
    let known = u32::try_from(steps.len()).expect("fewer than 2^32 migrations");
    loop {
        let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
        // Read inside the lock: another program may have migrated while this one waited.
        let version: u32 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version > known {
            return Err(DbError::Newer { file: version, known }.into());
        }
        let Some(step) = steps.get(version as usize) else { return Ok(()) };
        let (sql, may_change): (_, &[&str]) = match *step {
            Migration::Plain(sql) => (sql, &[]),
            Migration::Rebuild { sql, may_change } => (sql, may_change),
        };
        let before = counts(&tx)?;
        tx.execute_batch(sql)?;
        if matches!(step, Migration::Rebuild { .. }) {
            let after = counts(&tx)?;
            for (table, before) in before {
                let now = after.iter().find(|(t, _)| *t == table).map_or(0, |(_, n)| *n);
                if now != before && !may_change.contains(&table.as_str()) {
                    return Err(MigrationError::RowsLost { step: version + 1, table, before, after: now });
                }
            }
        }
        let orphans: i64 = tx.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r.get(0))?;
        if orphans > 0 {
            return Err(DbError::Orphans(orphans).into());
        }
        tx.pragma_update(None, "user_version", version + 1)?;
        tx.commit()?;
    }
}

/// R:postgres-text-refuses-the-nul. Text that PostgreSQL `text` and `jsonb` accept. A `String` is not one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DbText(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the text holds a NUL")]
pub struct HoldsNul;

impl DbText {
    /// For a name or an identifier.
    pub fn parse(text: impl Into<String>) -> Result<Self, HoldsNul> {
        let text = text.into();
        if text.contains('\0') { Err(HoldsNul) } else { Ok(Self(text)) }
    }
    /// For a document, a log or an error text, where the rest is worth keeping.
    #[must_use]
    pub fn cleaned(text: &str) -> Self {
        Self(text.replace('\0', ""))
    }
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// R:rows-are-locked-in-one-order. Ids in the one order in which every writer locks them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockOrder(Vec<i64>);

impl LockOrder {
    #[must_use]
    pub fn new(ids: impl IntoIterator<Item = i64>) -> Self {
        let mut ids: Vec<_> = ids.into_iter().collect();
        ids.sort_unstable();
        ids.dedup();
        Self(ids)
    }
    pub fn iter(&self) -> impl Iterator<Item = i64> + '_ {
        self.0.iter().copied()
    }
}
