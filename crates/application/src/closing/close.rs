use crate::{Error, Ledger, Result, report::year::load};

impl Ledger {
    /// 年を締める。残高を保存し、その年を直せなくする。古い年から順に締める
    pub fn close(&mut self, year: u16) -> Result<()> {
        self.start_year()?.filter(|s| *s <= year).ok_or(Error::NothingToClose(year))?;
        match self.next_to_close()? {
            Some(y) if y > year => return Err(Error::Closed(year)),
            Some(y) if y < year => return Err(Error::CloseFirst(y)),
            _ => {}
        }
        let next = load(&*self.repo, year)?.next()?;
        self.repo.close(year, &next)
    }
}
