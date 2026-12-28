use super::read_draft;
use crate::{Draft, EntryInput, Ledger, Result};

impl Ledger {
    /// 承認する前に内容を直す
    pub fn edit_draft(&mut self, seen: &Draft, year: u16, input: &EntryInput) -> Result<()> {
        seen.check_edit()?;
        self.store.edit_draft(seen, &read_draft(year, input)?)
    }
}
