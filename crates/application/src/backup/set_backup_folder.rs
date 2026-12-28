use crate::{BackupStore, Result};
use std::path::Path;

pub fn set_backup_folder(store: &mut dyn BackupStore, folder: &Path) -> Result<()> {
    store.set_backup_folder(folder)
}
