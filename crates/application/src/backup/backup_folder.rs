use crate::{Ledger, Result};
use std::path::PathBuf;

impl Ledger {
    pub fn backup_folder(&self) -> Result<PathBuf> {
        self.store.backup_folder()
    }
}
