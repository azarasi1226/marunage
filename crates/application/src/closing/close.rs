use crate::{Ledger, Result, report::load_year};

impl Ledger {
    /// 年を締める。残高を保存し、その年を直せなくする。古い年から順に締める
    pub fn close(&mut self, year: u16) -> Result<()> {
        self.closings()?.check_close(year)?;
        let next = load_year(&*self.store, year)?.0.next()?;
        self.store.close(year, &next)
    }
}
