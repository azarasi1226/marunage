use crate::{EntryView, Ledger, Result};

impl Ledger {
    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        self.repo.current(year)
    }
}
