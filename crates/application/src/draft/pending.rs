use super::DraftSet;
use crate::{Assistant, Ledger, Result};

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
