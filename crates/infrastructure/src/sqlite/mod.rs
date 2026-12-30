//! 帳簿をSQLiteに保存する。
use domain::{Date, Error, Result};
use rusqlite::{Connection, Row, Transaction, TransactionBehavior};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

mod account;
mod ai;
mod backup;
mod chat;
mod closing;
mod draft;
mod entry;
mod migrate;
mod mistake;
mod opening;
mod preference;
mod ratio;
mod recurring;
mod report;
mod setting_log;
mod source;
mod stock;
mod sync;
mod theme;

pub struct SqliteLedger {
    db: Connection,
    path: PathBuf,
    /// 選んでいないときの、バックアップの保存先
    backup_folder: PathBuf,
}

fn storage(e: rusqlite::Error) -> Error {
    Error::Storage(e.to_string())
}

fn file_error(e: std::io::Error) -> Error {
    Error::Storage(e.to_string())
}

/// 保存されている値が、決まりに合わない
fn broken(e: Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Null, Box::new(e))
}

/// 今の日時。世界時で残す
const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";

/// `from` 年の最初の日と、`to` 年の最後の日
fn days(from: u16, to: u16) -> [String; 2] {
    [format!("{from:04}-01-01"), format!("{to:04}-12-31")]
}

/// 空欄を、空の文字として読む
fn read_text(r: &Row, i: usize) -> rusqlite::Result<String> {
    Ok(r.get::<_, Option<String>>(i)?.unwrap_or_default())
}

fn read_date(r: &Row, i: usize) -> rusqlite::Result<Option<Date>> {
    r.get::<_, Option<String>>(i)?.map(|s| s.parse().map_err(broken)).transpose()
}

/// 番号を読む。`new` には、番号の型の `new` を渡す
fn read_id<T>(r: &Row, i: usize, new: fn(i64) -> Option<T>) -> rusqlite::Result<T> {
    new(r.get(i)?).ok_or_else(|| broken(Error::NotFound))
}

/// 空欄かもしれない番号を読む
fn read_id_or_none<T>(r: &Row, i: usize, new: fn(i64) -> Option<T>) -> rusqlite::Result<Option<T>> {
    r.get::<_, Option<i64>>(i)?.map(|_| read_id(r, i, new)).transpose()
}

/// いま足した行の番号
fn added_id<T>(db: &Connection, new: fn(i64) -> Option<T>) -> Result<T> {
    new(db.last_insert_rowid()).ok_or(Error::NotFound)
}

impl SqliteLedger {
    /// バックアップは、帳簿の隣の `backup` に置く
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_with(path, path.with_file_name("backup"))
    }

    /// `backup_folder` は、保存先を選んでいないときに使うフォルダ
    pub fn open_with(path: &Path, backup_folder: PathBuf) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(file_error)?;
        }
        let db = Connection::open(path).map_err(storage)?;
        db.pragma_update(None, "journal_mode", "WAL").map_err(storage)?;
        let fresh = migrate::is_empty(&db)?;
        let old = migrate::outdated(&db)?;
        let mut ledger = Self { db, path: path.into(), backup_folder };
        if let Some(version) = old {
            ledger.keep_old(version)?;
        }
        ledger.setup()?;
        if fresh {
            ledger.note_fresh()?;
        }
        Ok(ledger)
    }

    pub fn in_memory() -> Result<Self> {
        let folder = std::env::temp_dir().join("marunage-backup");
        let db = Connection::open_in_memory().map_err(storage)?;
        let mut ledger = Self { db, path: folder.join("memory.db"), backup_folder: folder };
        ledger.setup()?;
        Ok(ledger)
    }

    fn setup(&mut self) -> Result<()> {
        self.db.busy_timeout(Duration::from_secs(5)).map_err(storage)?;
        migrate::migrate(&mut self.db)
    }

    /// ここから確定するまでを、1つのまとまりにする。途中でやめれば、何も変わらない
    fn begin(&mut self) -> Result<Transaction<'_>> {
        self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)
    }
}
