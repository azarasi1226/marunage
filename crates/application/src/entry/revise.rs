use super::{Action, EntryInput, parse};
use crate::{Ledger, Result};

impl Ledger {
    pub fn revise(&mut self, no: i64, base_rev: i64, year: u16, input: &EntryInput, reason: &str) -> Result<()> {
        let body = Some(parse(year, input)?);
        self.change(no, base_rev, Action::Update, body, reason)
    }
}
