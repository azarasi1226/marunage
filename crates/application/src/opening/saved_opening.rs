use super::Opening;
use crate::{Ledger, Result, Role};
use domain::role_id;

impl Ledger {
    pub fn saved_opening(&self) -> Result<Opening> {
        let Some(e) = self.store.opening()? else { return Ok(Opening::default()) };
        if e.deleted {
            return Ok(Opening { rev: e.rev, ..Default::default() });
        }
        let capital = role_id(&self.store.accounts()?, Role::Capital)?;
        let items = e.body.lines().iter().filter(|l| l.account_id() != capital);
        let items = items.map(|l| (l.account_id(), l.amount().yen().to_string()));
        Ok(Opening { rev: e.rev, year: e.body.date().year(), items: items.collect() })
    }
}
