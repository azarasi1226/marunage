use crate::{Backup, BackupStore, Result};

/// 帳簿の全部を、バックアップの中身に戻す。いまの帳簿は、先に保存しておく。保存先は変えない
pub fn restore_backup(store: &mut dyn BackupStore, backup: &Backup) -> Result<()> {
    let folder = store.backup_folder()?;
    store.save_backup(false)?;
    store.restore_backup(&backup.path)?;
    store.set_backup_folder(&folder)
}
