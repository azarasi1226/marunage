use crate::{Ledger, Result};

impl Ledger {
    /// 自分で足して、まだ使っていない科目だけを消せる
    pub fn delete_account(&mut self, id: i64) -> Result<()> {
        self.chart()?.check_delete(id)?;
        self.store.delete_account(id)
    }
}
