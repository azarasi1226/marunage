//! marunage.exe の入り口。保存先を作り、機能につないで、画面に渡す。
//! 引数で帳簿のファイルを選べる: marunage.exe 帳簿.db
#![cfg_attr(windows, windows_subsystem = "windows")]
use application::Ledger;
use chrono::Datelike;
use infrastructure::SqliteLedger;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let store = match std::env::args_os().nth(1) {
        Some(path) => SqliteLedger::open(path.as_ref())?,
        // 試作用の帳簿。本番の帳簿とは、バックアップも分ける
        None => {
            let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("marunage");
            let store = SqliteLedger::open(&base.join("trial.db"))?;
            match dirs::document_dir() {
                Some(documents) => store.with_backup_folder(documents.join("まるなげ確定申告(試作)")),
                None => store,
            }
        }
    };
    let now = chrono::Local::now().date_naive();
    let today = presentation::Today { year: now.year() as u16, month: now.month() as u8, day: now.day() as u8 };
    presentation::run(Ledger::new(Box::new(store)), today)
}
