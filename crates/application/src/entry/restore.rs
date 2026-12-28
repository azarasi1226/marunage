use crate::{Error, Ledger, Result};

impl Ledger {
    /// 消した仕訳を、消す前の内容で戻す
    pub fn restore(&mut self, no: i64) -> Result<()> {
        let entry = self.store.find_entry(no)?.ok_or(Error::NotFound)?;
        self.store.append(entry.restore()?).map(|_| ())
    }
}
