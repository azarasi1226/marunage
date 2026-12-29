//! 画面の設定。名前と値の組で残す。
use super::{SqliteLedger, storage};
use domain::Result;
use rusqlite::OptionalExtension;

impl SqliteLedger {
    pub(super) fn preference(&self, name: &str) -> Result<Option<String>> {
        let sql = "SELECT value FROM preferences WHERE name=?";
        self.db.query_row(sql, [name], |r| r.get(0)).optional().map_err(storage)
    }

    pub(super) fn set_preference(&self, name: &str, value: &str) -> Result<()> {
        let sql = "INSERT INTO preferences VALUES (?1, ?2) ON CONFLICT (name) DO UPDATE SET value=?2";
        self.db.execute(sql, [name, value]).map(|_| ()).map_err(storage)
    }

    pub(super) fn clear_preference(&self, name: &str) -> Result<()> {
        self.db.execute("DELETE FROM preferences WHERE name=?", [name]).map(|_| ()).map_err(storage)
    }
}
