use crate::{Entry, Ledger, Result};

impl Ledger {
    pub fn history(&self, no: i64) -> Result<Vec<Entry>> {
        self.repo.history(no)
    }
}
