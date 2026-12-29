use super::{COLUMNS, Names, views};
use crate::sqlite::{SqliteLedger, days, storage};
use application::{EntriesQueryService, EntryView};
use domain::Result;

impl EntriesQueryService for SqliteLedger {
    fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        let sql = format!(
            "SELECT {COLUMNS} FROM current_entries WHERE kind='normal' AND date BETWEEN ? AND ? ORDER BY date, entry_no"
        );
        let mut entries = views(&self.db, &sql, days(year, year)).map_err(storage)?;
        let names = Names::read(self)?;
        entries.iter_mut().for_each(|e| names.renew(e));
        Ok(entries)
    }
}
