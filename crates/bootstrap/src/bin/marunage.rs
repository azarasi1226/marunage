//! marunage.exe の入り口。保存先を作り、機能につないで、画面に渡す。
//! 引数で帳簿のファイルを選べる: marunage.exe 帳簿.db
#![cfg_attr(windows, windows_subsystem = "windows")]
use application::Ledger;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let now = jiff::ZonedDateTime::now();
    let today = presentation::Today { year: now.year() as u16, month: now.month() as u8, day: now.day() as u8 };
    presentation::run(Ledger::new(Box::new(bootstrap::open_ledger()?)), today)
}
