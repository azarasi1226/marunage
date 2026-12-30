use crate::sqlite::{SqliteLedger, entry::find, read_id, storage};
use domain::{Entry, EntryNo, OpeningRepository, Result};
use rusqlite::OptionalExtension;

/// 使い始めの年を残す名前
const START: &str = "start_year";

impl OpeningRepository for SqliteLedger {
    fn opening(&self) -> Result<Option<Entry>> {
        let sql = "SELECT no FROM entries WHERE kind='opening'";
        match self.db.query_row(sql, [], |r| read_id(r, 0, EntryNo::new)).optional().map_err(storage)? {
            Some(no) => find(&self.db, no),
            None => Ok(None),
        }
    }

    fn chosen_start(&self) -> Result<Option<u16>> {
        Ok(self.preference(START)?.and_then(|year| year.parse().ok()))
    }

    fn choose_start(&mut self, year: u16) -> Result<()> {
        self.set_preference(START, &year.to_string())
    }
}
