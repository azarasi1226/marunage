//! 画面とMCPで、同じ帳簿を開く。
use application::{Date, Result};
use infrastructure::SqliteLedger;
use std::path::{Path, PathBuf};

/// このソフトのファイルを置く場所
pub fn folder() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("marunage")
}

/// 1つ目の引数の帳簿。なければ、いつもの帳簿
pub fn book() -> PathBuf {
    match std::env::args_os().nth(1) {
        Some(path) => std::path::absolute(&path).unwrap_or_else(|_| path.into()),
        // 試作用の帳簿。本番の帳簿とは、バックアップも分ける
        None => folder().join("trial.db"),
    }
}

pub fn today() -> Result<Date> {
    let now = jiff::ZonedDateTime::now();
    Date::new(now.year() as u16, now.month() as u8, now.day() as u8)
}

pub fn open_ledger(book: &Path) -> Result<SqliteLedger> {
    let store = SqliteLedger::open(book)?;
    Ok(match dirs::document_dir() {
        Some(documents) if book.parent() == Some(&folder()) => {
            store.with_backup_folder(documents.join("まるなげ会計(試作)"))
        }
        _ => store,
    })
}
