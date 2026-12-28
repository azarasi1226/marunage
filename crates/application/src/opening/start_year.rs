use crate::{Ledger, Result};

pub trait FirstYearQueryService {
    /// 一番古い仕訳の年。使い始めの残高は含めない
    fn first_year(&self) -> Result<Option<u16>>;
}

impl Ledger {
    /// 使い始めの年。まだ何も入っていなければ `None`
    pub fn start_year(&self) -> Result<Option<u16>> {
        match self.store.opening()?.filter(|e| !e.deleted) {
            Some(e) => Ok(Some(e.body.date().year())),
            None => self.store.first_year(),
        }
    }
}
