use crate::{BackupStore, Result};
use std::path::PathBuf;

pub fn backup_folder(store: &dyn BackupStore) -> Result<PathBuf> {
    store.backup_folder()
}
