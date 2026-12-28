use crate::{BackupStore, Result};

/// 自動のバックアップを残す数
const KEEP: usize = 30;

/// ソフトを閉じるときに呼ぶ。何も変えていなければ保存しない。
/// 自動のものだけ、古いものから消す
pub fn auto_backup(store: &dyn BackupStore) -> Result<()> {
    if !store.changed() {
        return Ok(());
    }
    store.save_backup(true)?;
    let backups = store.backups()?;
    backups.iter().filter(|b| b.auto).skip(KEEP).try_for_each(|old| store.delete_backup(old))
}
