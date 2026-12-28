use crate::{Ledger, Result};
use domain::Revision;

impl Ledger {
    pub fn remove(&mut self, no: i64, base_rev: i64, reason: &str) -> Result<()> {
        self.store.append(Revision::delete(no, base_rev, reason)).map(|_| ())
    }
}
