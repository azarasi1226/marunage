use crate::{Ledger, Result, Theme};

impl Ledger {
    /// 選んだ配色。まだ選んでいなければ `None`
    pub fn saved_theme(&self) -> Result<Option<Theme>> {
        self.store.theme()
    }
}
