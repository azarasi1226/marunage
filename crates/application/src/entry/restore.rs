use crate::{Ledger, Result};
use domain::Revision;

impl Ledger {
    /// 消した仕訳を、消す前の内容で戻す
    pub fn restore(&mut self, no: i64) -> Result<()> {
        let revision = Revision::restore(&self.repo.history(no)?)?;
        self.repo.append(revision).map(|_| ())
    }
}
