//! 帳簿をSQLiteに保存する。
use domain::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

mod account;
mod backup;
mod chat;
mod closing;
mod draft;
mod entry;
mod mistake;
mod opening;
mod ratio;
mod recurring;
mod report;
mod source;
mod stock;
mod sync;
mod theme;

const MIGRATIONS: [&str; 23] = [
    include_str!("../../migrations/0001_init.sql"),
    include_str!("../../migrations/0002_accounts.sql"),
    include_str!("../../migrations/0003_opening.sql"),
    include_str!("../../migrations/0004_closings.sql"),
    include_str!("../../migrations/0005_statement_lines.sql"),
    include_str!("../../migrations/0006_stock.sql"),
    include_str!("../../migrations/0007_preferences.sql"),
    include_str!("../../migrations/0008_watches.sql"),
    include_str!("../../migrations/0009_draft_blank_account.sql"),
    include_str!("../../migrations/0010_chats.sql"),
    include_str!("../../migrations/0011_sources.sql"),
    include_str!("../../migrations/0012_twins.sql"),
    include_str!("../../migrations/0013_papers.sql"),
    include_str!("../../migrations/0014_receipt_twins.sql"),
    include_str!("../../migrations/0015_bills.sql"),
    include_str!("../../migrations/0016_doubts.sql"),
    include_str!("../../migrations/0017_drop_unused.sql"),
    include_str!("../../migrations/0018_distinct.sql"),
    include_str!("../../migrations/0019_hidden.sql"),
    include_str!("../../migrations/0020_undo_reject.sql"),
    include_str!("../../migrations/0021_no_undo_reject.sql"),
    include_str!("../../migrations/0022_years.sql"),
    include_str!("../../migrations/0023_chat_year.sql"),
];

pub struct SqliteLedger {
    db: Connection,
    /// 開いたときの、変更の数。いまと違えば、帳簿を変えている
    opened_at: u64,
    /// 選んでいないときの、バックアップの保存先
    backup_folder: PathBuf,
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
        // 帳簿の形を変える前に、元のまま隣に残す
        let done = version(&db)?;
        let old = path.with_extension(format!("v{done}.db"));
        if (1..MIGRATIONS.len()).contains(&done) && !old.exists() {
            backup::save(&db, &old)?;
        }
        Self::setup(db, path.with_file_name("backup"))
    }
    pub fn in_memory() -> Result<Self> {
        Self::setup(Connection::open_in_memory().map_err(storage)?, std::env::temp_dir().join("marunage-backup"))
    }
    /// バックアップの保存先を選んでいないときに使うフォルダ
    pub fn with_backup_folder(self, backup_folder: PathBuf) -> Self {
        Self { backup_folder, ..self }
    }
    fn setup(mut db: Connection, backup_folder: PathBuf) -> Result<Self> {
        db.busy_timeout(Duration::from_secs(5)).map_err(storage)?;
        migrate(&mut db)?;
        Ok(Self { opened_at: db.total_changes(), db, backup_folder })
    }
}

fn version(db: &Connection) -> Result<usize> {
    let done: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(storage)?;
    Ok(usize::try_from(done).unwrap_or(usize::MAX))
}

/// 済んだ番号を user_version に残し、続きだけを実行する
fn migrate(db: &mut Connection) -> Result<()> {
    // 表を作り直す間に、つながった行まで消えないように、その間だけ外す。外すのは、まとまりの外でしかできない
    db.pragma_update(None, "foreign_keys", false).map_err(storage)?;
    let done = update(db);
    db.pragma_update(None, "foreign_keys", true).map_err(storage)?;
    done
}

fn update(db: &mut Connection) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
    let done = version(&tx)?;
    if done > MIGRATIONS.len() {
        return Err(Error::Storage("帳簿が、このソフトより新しい版で作られています".into()));
    }
    for sql in &MIGRATIONS[done..] {
        tx.execute_batch(sql).map_err(storage)?;
    }
    if done < MIGRATIONS.len() {
        let loose = tx.prepare("PRAGMA foreign_key_check").and_then(|mut q| q.exists([])).map_err(storage)?;
        if loose {
            return Err(Error::Storage("帳簿を新しい形にできませんでした。元の帳簿は変えていません".into()));
        }
    }
    tx.pragma_update(None, "user_version", MIGRATIONS.len() as i64).map_err(storage)?;
    tx.commit().map_err(storage)
}
