use super::{Action, EntryInput, NewRevision, parse};
use crate::{Ledger, Result};

impl Ledger {
    pub fn register(&mut self, year: u16, input: &EntryInput) -> Result<i64> {
        let body = Some(parse(year, input)?);
        self.repo.append(NewRevision { opening: false, target: None, action: Action::Create, body, reason: None })
    }
}
