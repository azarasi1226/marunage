use crate::{Ledger, Result};

impl Ledger {
    /// 締めている一番新しい年
    pub fn closed_through(&self) -> Result<Option<u16>> {
        self.store.closed_through()
    }
}
