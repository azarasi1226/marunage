use crate::{Backup, BackupStore, Result};

/// 保存先にあるバックアップ。新しい順
pub fn backups(store: &dyn BackupStore) -> Result<Vec<Backup>> {
    store.backups()
}
