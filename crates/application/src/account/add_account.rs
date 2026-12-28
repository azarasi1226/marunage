use super::AccountInput;
use crate::{Kind, Ledger, Result};

impl Ledger {
    pub fn add_account(&mut self, kind: Kind, input: &AccountInput) -> Result<i64> {
        let account = self.chart()?.add(kind, &input.name, input.place, input.shown)?;
        self.store.save_account(&account)
    }
}
