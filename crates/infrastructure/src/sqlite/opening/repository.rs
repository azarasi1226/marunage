use crate::sqlite::{SqliteLedger, entry::find, read_id, storage};
use domain::{Entry, EntryNo, OpeningRepository, Result};
use rusqlite::OptionalExtension;

impl OpeningRepository for SqliteLedger {
    fn opening(&self) -> Result<Option<Entry>> {
        let sql = "SELECT no FROM entries WHERE kind='opening'";
        match self.db.query_row(sql, [], |r| read_id(r, 0, EntryNo::new)).optional().map_err(storage)? {
            Some(no) => find(&self.db, no),
            None => Ok(None),
        }
    }
}
