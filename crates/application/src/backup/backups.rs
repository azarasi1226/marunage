use crate::{Backup, Ledger, Result};

impl Ledger {
    /// 保存先にあるバックアップ。新しい順
    pub fn backups(&self) -> Result<Vec<Backup>> {
        self.store.backups()
    }
}
