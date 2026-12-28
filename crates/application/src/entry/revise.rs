use super::EntryInput;
use crate::{Ledger, Result};
use domain::Revision;

impl Ledger {
    pub fn revise(&mut self, no: i64, base_rev: i64, year: u16, input: &EntryInput, reason: &str) -> Result<()> {
        self.store.append(Revision::update(no, base_rev, input.read(year)?, reason)).map(|_| ())
    }
}
