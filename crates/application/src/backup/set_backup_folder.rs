use crate::{Ledger, Result};
use std::path::Path;

impl Ledger {
    pub fn set_backup_folder(&mut self, folder: &Path) -> Result<()> {
        self.store.set_backup_folder(folder)
    }
}
