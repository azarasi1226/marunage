use crate::{Error, Ledger, Result};

impl Ledger {
    pub fn reject(&mut self, ids: &[i64]) -> Result<()> {
        if ids.is_empty() {
            return Err(Error::Empty);
        }
        self.store.reject(ids)
    }
}
