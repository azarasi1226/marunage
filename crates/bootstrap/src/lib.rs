//! 画面とMCPで、同じ帳簿を開く。
use infrastructure::SqliteLedger;

/// 1つ目の引数の帳簿を開く。なければ、いつもの帳簿を開く
pub fn open_ledger() -> application::Result<SqliteLedger> {
    if let Some(path) = std::env::args_os().nth(1) {
        return SqliteLedger::open(path.as_ref());
    }
    // 試作用の帳簿。本番の帳簿とは、バックアップも分ける
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("marunage");
    let store = SqliteLedger::open(&base.join("trial.db"))?;
    Ok(match dirs::document_dir() {
        Some(documents) => store.with_backup_folder(documents.join("まるなげ確定申告(試作)")),
        None => store,
    })
}
