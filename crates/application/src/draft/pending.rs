use crate::{Assistant, DraftSet, Ledger, Result};

impl Ledger {
    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        self.repo.pending()
    }
}

impl Assistant {
    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        self.repo.pending()
    }
}
