use crate::{BackupStore, Result};
use std::path::Path;

/// 帳簿の全部を、バックアップの中身に戻す。いまの帳簿は、先に保存しておく。保存先は変えない
pub fn restore_backup(store: &mut dyn BackupStore, file: &Path) -> Result<()> {
    // 使えないファイルなら、保存も増やさない
    store.glance(Some(file))?;
    let folder = store.backup_folder()?;
    store.save_backup(true)?;
    store.restore_backup(file)?;
    store.set_backup_folder(&folder)
}
