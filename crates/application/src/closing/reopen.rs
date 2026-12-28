use crate::{Ledger, Result};

impl Ledger {
    /// 締めを外す。残高は後の年に続くので、それより後の年の締めも外し、外した年を返す
    pub fn reopen(&mut self, year: u16) -> Result<Vec<u16>> {
        self.closings()?.check_reopen(year)?;
        self.store.reopen(year)
    }
}
