use super::EntryInput;
use crate::{Ledger, Result};
use domain::Revision;

impl Ledger {
    pub fn register(&mut self, year: u16, input: &EntryInput) -> Result<i64> {
        self.store.append(Revision::create(input.read(year)?))
    }
}
