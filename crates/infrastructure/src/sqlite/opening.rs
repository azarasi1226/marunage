//! 使い始めの残高。
use super::{
    SqliteLedger,
    entry::{COLUMNS, views},
    storage,
};
use application::{EntryView, OpeningRepository, Result};

impl OpeningRepository for SqliteLedger {
    fn opening(&self) -> Result<Option<EntryView>> {
        let sql = format!(
            "SELECT {COLUMNS} FROM entry_revisions
              WHERE entry_no=(SELECT no FROM entries WHERE kind='opening') ORDER BY rev DESC LIMIT 1"
        );
        Ok(views(&self.db, &sql, []).map_err(storage)?.pop())
    }
}
