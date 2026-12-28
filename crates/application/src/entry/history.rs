use crate::{EntryView, Ledger, Result};

impl Ledger {
    pub fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        self.repo.history(no)
    }
}
