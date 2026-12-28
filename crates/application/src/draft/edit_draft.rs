use super::read_draft;
use crate::{Draft, DraftRepository, EntryInput, Result};

/// 承認する前に内容を直す
pub fn edit_draft(drafts: &mut dyn DraftRepository, seen: &Draft, year: u16, input: &EntryInput) -> Result<()> {
    seen.check_edit()?;
    drafts.edit_draft(seen, &read_draft(year, input)?)
}
