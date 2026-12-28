//! marunage-mcp.exe の入り口。AIアプリが起動し、標準入出力でやり取りする。
//! 引数で帳簿のファイルを選べる: marunage-mcp.exe 帳簿.db
use application::{Assistant, Date, Result};
use std::error::Error;

fn today() -> Result<Date> {
    let now = jiff::ZonedDateTime::now();
    Date::new(now.year() as u16, now.month() as u8, now.day() as u8)
}

fn main() -> std::result::Result<(), Box<dyn Error>> {
    mcp::run(Assistant::new(Box::new(bootstrap::open_ledger(&bootstrap::book())?), "AI"), today)
}
