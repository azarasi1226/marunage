use crate::{Backup, Ledger, Result};

impl Ledger {
    /// 帳簿の全部を、バックアップの中身に戻す。いまの帳簿は、先に保存しておく。保存先は変えない
    pub fn restore_backup(&mut self, backup: &Backup) -> Result<()> {
        let folder = self.store.backup_folder()?;
        self.store.save_backup(false)?;
        self.store.restore_backup(&backup.path)?;
        self.store.set_backup_folder(&folder)
    }
}
