//! marunage-mcp の入り口。AIアプリが起動し、標準入出力でやり取りする。
//! 引数で帳簿のファイルを選べる: marunage-mcp 帳簿.db
//! 続けて年を書くと、案を出せるのはその年だけになる: marunage-mcp 帳簿.db 2027
use application::Assistant;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let year = std::env::args().nth(2).map(|year| year.parse()).transpose()?;
    let ledger = bootstrap::open_ledger(&bootstrap::book())?;
    mcp::run(Assistant::new(Box::new(ledger), "AI").only(year), bootstrap::today)
}
