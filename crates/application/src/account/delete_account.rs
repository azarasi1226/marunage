use crate::{Error, Ledger, Result};

impl Ledger {
    /// 自分で足して、まだ使っていない科目だけを消せる
    pub fn delete_account(&mut self, id: i64) -> Result<()> {
        if !self.changeable(id)?.own {
            return Err(Error::FixedAccount);
        }
        self.repo.delete_account(id)
    }
}
