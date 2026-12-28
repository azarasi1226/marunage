use crate::{Entry, Ledger, Result};

impl Ledger {
    pub fn entries(&self, year: u16) -> Result<Vec<Entry>> {
        self.repo.current(year)
    }
}
