use super::{DraftView, parse_draft};
use crate::{EntryInput, Ledger, Result};

impl Ledger {
    /// 承認する前に内容を直す
    pub fn edit_draft(&mut self, seen: &DraftView, year: u16, input: &EntryInput) -> Result<()> {
        self.repo.edit_draft(seen, &parse_draft(year, input)?)
    }
}
