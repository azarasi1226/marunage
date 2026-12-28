use crate::{Ledger, Result};

/// 自動のバックアップを残す数
const KEEP: usize = 30;

impl Ledger {
    /// ソフトを閉じるときに呼ぶ。何も変えていなければ保存しない。
    /// 自動のものだけ、古いものから消す
    pub fn auto_backup(&self) -> Result<()> {
        if !self.store.changed() {
            return Ok(());
        }
        self.store.save_backup(true)?;
        let backups = self.store.backups()?;
        backups.iter().filter(|b| b.auto).skip(KEEP).try_for_each(|old| self.store.delete_backup(old))
    }
}
