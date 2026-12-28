use crate::{BackupStore, Result};

pub fn save_backup(store: &dyn BackupStore) -> Result<()> {
    store.save_backup(false)
}
