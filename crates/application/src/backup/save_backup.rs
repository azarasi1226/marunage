use crate::{Ledger, Result};

impl Ledger {
    pub fn save_backup(&self) -> Result<()> {
        self.store.save_backup(false)
    }
}
