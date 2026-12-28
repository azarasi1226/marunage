//! marunage.exe の入り口。保存先を作り、機能につないで、画面に渡す。
//! 引数で帳簿のファイルを選べる: marunage.exe 帳簿.db
#![cfg_attr(windows, windows_subsystem = "windows")]
use application::Ledger;
use chrono::Datelike;
use infrastructure::SqliteLedger;
use std::{error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    // 試作用の帳簿。本番の帳簿とは分ける
    let trial = || {
        let base = std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
        base.join("marunage").join("trial.db")
    };
    let path = std::env::args_os().nth(1).map_or_else(trial, PathBuf::from);
    let store = SqliteLedger::open(&path)?;
    let now = chrono::Local::now().date_naive();
    let today = presentation::Today { year: now.year() as u16, month: now.month() as u8, day: now.day() as u8 };
    presentation::run(Ledger::new(Box::new(store)), today)
}
