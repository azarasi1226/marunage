use crate::{Ledger, Result};

impl Ledger {
    /// 次に締める年。何も入っていなければ `None`
    pub fn next_to_close(&self) -> Result<Option<u16>> {
        Ok(self.repo.closed_through()?.map(|y| y + 1).or(self.start_year()?))
    }
}
