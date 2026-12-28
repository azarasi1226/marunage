//! 画面とMCPで、同じ帳簿を開く。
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

pub fn open_ledger(book: &Path) -> application::Result<SqliteLedger> {
    let store = SqliteLedger::open(book)?;
    Ok(match dirs::document_dir() {
        Some(documents) if book.parent() == Some(&folder()) => {
            store.with_backup_folder(documents.join("まるなげ確定申告(試作)"))
        }
        _ => store,
    })
}
