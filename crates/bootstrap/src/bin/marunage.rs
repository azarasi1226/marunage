//! marunage の入り口。保存先を作り、機能につないで、画面に渡す。
//! 引数で帳簿のファイルを選べる: marunage 帳簿.db
#![cfg_attr(windows, windows_subsystem = "windows")]
use application::Ledger;
use infrastructure::{ClaudeCode, LocalFiles, PdfPrinter};
use std::{env::consts::EXE_SUFFIX, error::Error, sync::Arc};

fn main() -> Result<(), Box<dyn Error>> {
    let now = jiff::ZonedDateTime::now();
    let today = presentation::Today { year: now.year() as u16, month: now.month() as u8, day: now.day() as u8 };
    let book = bootstrap::book();
    // AIは、隣にあるMCPサーバーを通して同じ帳簿を読む
    let server = std::env::current_exe()?.with_file_name(format!("marunage-mcp{EXE_SUFFIX}"));
    let ai = ClaudeCode::new(&book, server, &bootstrap::folder().join("ai"));
    presentation::run(
        Ledger::new(Box::new(bootstrap::open_ledger(&book)?)),
        Arc::new(ai),
        Arc::new(LocalFiles),
        Arc::new(PdfPrinter),
        today,
    )
}
