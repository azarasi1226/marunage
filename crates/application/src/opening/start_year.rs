use crate::{Action, Ledger, Result, text::year_of};

impl Ledger {
    /// 使い始めの年。まだ何も入っていなければ `None`
    pub fn start_year(&self) -> Result<Option<u16>> {
        match self.repo.opening()?.filter(|e| e.action != Action::Delete) {
            Some(e) => Ok(Some(year_of(&e.date)?)),
            None => self.repo.first_year(),
        }
    }
}
