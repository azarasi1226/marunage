use super::{COLUMNS, views};
use crate::sqlite::{SqliteLedger, storage};
use application::{EntryView, HistoryQueryService};
use domain::{EntryNo, Result};

impl HistoryQueryService for SqliteLedger {
    fn history(&self, no: EntryNo) -> Result<Vec<EntryView>> {
        let sql = format!("SELECT {COLUMNS} FROM entry_revisions WHERE entry_no=? ORDER BY rev");
        views(&self.db, &sql, [no.get()]).map_err(storage)
    }
}
