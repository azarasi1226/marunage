use crate::sqlite::SqliteLedger;
use application::{BookedQueryService, HappenedQueryService};
use domain::{Happened, Result};

impl HappenedQueryService for SqliteLedger {
    fn happened(&self, from: u16, to: u16) -> Result<Vec<Happened>> {
        Ok(self.booked(from, to)?.into_iter().map(|b| b.item).collect())
    }
}
