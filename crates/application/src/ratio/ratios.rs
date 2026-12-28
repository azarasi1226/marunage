use crate::{Ledger, Ratio, Result};

impl Ledger {
    pub fn ratios(&self, year: u16) -> Result<Vec<Ratio>> {
        Ok(self.store.ratios(year)?.into_iter().filter(|r| !r.1.is_full()).collect())
    }
}
