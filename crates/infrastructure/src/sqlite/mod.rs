//! 帳簿をSQLiteに保存する。
use domain::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};
use std::{path::Path, time::Duration};

mod account;
mod closing;
mod draft;
mod entry;
mod opening;
mod ratio;
mod report;
mod stock;
mod theme;

const MIGRATIONS: [&str; 7] = [
    include_str!("../../migrations/0001_init.sql"),
    include_str!("../../migrations/0002_accounts.sql"),
    include_str!("../../migrations/0003_opening.sql"),
    include_str!("../../migrations/0004_closings.sql"),
    include_str!("../../migrations/0005_statement_lines.sql"),
    include_str!("../../migrations/0006_stock.sql"),
    include_str!("../../migrations/0007_preferences.sql"),
];

pub struct SqliteLedger {
    db: Connection,
}

fn storage(e: rusqlite::Error) -> Error {
    Error::Storage(e.to_string())
}

/// 保存されている値が、決まりに合わない
fn broken(e: Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Null, Box::new(e))
}

impl SqliteLedger {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::Storage(e.to_string()))?;
        }
        let db = Connection::open(path).map_err(storage)?;
        db.pragma_update(None, "journal_mode", "WAL").map_err(storage)?;
        Self::setup(db)
    }
    pub fn in_memory() -> Result<Self> {
        Self::setup(Connection::open_in_memory().map_err(storage)?)
    }
    fn setup(mut db: Connection) -> Result<Self> {
        db.busy_timeout(Duration::from_secs(5)).map_err(storage)?;
        db.pragma_update(None, "foreign_keys", true).map_err(storage)?;
        migrate(&mut db)?;
        Ok(Self { db })
    }
}

/// 済んだ番号を user_version に残し、続きだけを実行する
fn migrate(db: &mut Connection) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
    let done: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(storage)?;
    let done = usize::try_from(done).unwrap_or(usize::MAX);
    if done > MIGRATIONS.len() {
        return Err(Error::Storage("帳簿が、このソフトより新しい版で作られています".into()));
    }
    for sql in &MIGRATIONS[done..] {
        tx.execute_batch(sql).map_err(storage)?;
    }
    tx.pragma_update(None, "user_version", MIGRATIONS.len() as i64).map_err(storage)?;
    tx.commit().map_err(storage)
}
