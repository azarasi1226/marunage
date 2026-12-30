use crate::{BackupStore, Result};

/// 自動のバックアップを残す数
const KEEP: usize = 30;

/// ソフトを開いたとき、使っている間の1時間ごと、閉じるときに呼ぶ。保存したら `true`。
/// 自動のものだけ、古いものから消す
pub fn auto_backup(store: &dyn BackupStore) -> Result<bool> {
    if !store.save_daily()? {
        return Ok(false);
    }
    let backups = store.backups()?;
    backups.iter().filter(|b| b.auto).skip(KEEP).try_for_each(|old| store.delete_backup(old))?;
    Ok(true)
}
