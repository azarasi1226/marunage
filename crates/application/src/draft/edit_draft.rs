use super::read_draft;
use crate::{Draft, DraftRepository, EntryInput, Result};

/// 承認する前に内容を直す。`others` は、科目だけを同じにする
pub fn edit_draft(
    drafts: &mut dyn DraftRepository,
    seen: &Draft,
    year: u16,
    input: &EntryInput,
    others: &[&Draft],
) -> Result<()> {
    seen.editable()?;
    let body = read_draft(year, input)?;
    let mut items = vec![];
    for other in others {
        items.push((*other, other.editable()?.clone().with_accounts_of(&body)));
    }
    items.push((seen, body));
    drafts.edit_drafts(&items)
}
