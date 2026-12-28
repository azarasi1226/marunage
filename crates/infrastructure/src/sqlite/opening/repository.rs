use crate::sqlite::{SqliteLedger, entry::find, storage};
use domain::{Entry, OpeningRepository, Result};
use rusqlite::OptionalExtension;

impl OpeningRepository for SqliteLedger {
    fn opening(&self) -> Result<Option<Entry>> {
        let sql = "SELECT no FROM entries WHERE kind='opening'";
        match self.db.query_row(sql, [], |r| r.get(0)).optional().map_err(storage)? {
            Some(no) => find(&self.db, no),
            None => Ok(None),
        }
    }
}
