use crate::{Ledger, Result, Theme};

impl Ledger {
    pub fn set_theme(&mut self, theme: Theme) -> Result<()> {
        self.store.set_theme(theme)
    }
}
