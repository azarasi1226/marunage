use super::{COLUMNS, views};
use crate::sqlite::{SqliteLedger, storage};
use application::{EntryView, HistoryQueryService};
use domain::Result;

impl HistoryQueryService for SqliteLedger {
    fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        let sql = format!("SELECT {COLUMNS} FROM entry_revisions WHERE entry_no=? ORDER BY rev");
        views(&self.db, &sql, [no]).map_err(storage)
    }
}
