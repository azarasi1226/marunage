use super::AccountInput;
use crate::{Ledger, Result};

impl Ledger {
    pub fn change_account(&mut self, id: i64, input: &AccountInput) -> Result<()> {
        let account = self.chart()?.change(id, &input.name, input.place, input.shown)?;
        self.store.save_account(&account).map(|_| ())
    }
}
