use super::Opening;
use crate::{Action, Ledger, Result, Role, account::role_id, text::year_of};

impl Ledger {
    pub fn saved_opening(&self) -> Result<Opening> {
        let Some(e) = self.repo.opening()? else { return Ok(Opening::default()) };
        if e.action == Action::Delete {
            return Ok(Opening { rev: e.rev, ..Default::default() });
        }
        let capital = role_id(&self.repo.accounts()?, Role::Capital)?;
        let items = e.lines.iter().filter(|l| l.account_id != capital).map(|l| (l.account_id, l.amount.to_string()));
        Ok(Opening { rev: e.rev, year: year_of(&e.date)?, items: items.collect() })
    }
}
