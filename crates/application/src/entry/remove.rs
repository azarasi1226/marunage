use super::Action;
use crate::{Ledger, Result};

impl Ledger {
    pub fn remove(&mut self, no: i64, base_rev: i64, reason: &str) -> Result<()> {
        self.change(no, base_rev, Action::Delete, None, reason)
    }
}
