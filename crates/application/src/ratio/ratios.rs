use super::Ratio;
use crate::{Ledger, Result};

impl Ledger {
    pub fn ratios(&self, year: u16) -> Result<Vec<Ratio>> {
        Ok(self.repo.ratios(year)?.into_iter().filter(|r| r.1 < 10_000).collect())
    }
}
