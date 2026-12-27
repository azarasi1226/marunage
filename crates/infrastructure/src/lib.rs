//! 外の世界とのやり取りの実装。技術ごとにファイルを分ける。
mod sqlite;

pub use sqlite::SqliteLedger;
