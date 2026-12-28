//! 外の世界とのやり取りの実装。技術ごとにファイルを分ける。
mod ai;
mod sqlite;

pub use ai::ClaudeCode;
pub use sqlite::SqliteLedger;
