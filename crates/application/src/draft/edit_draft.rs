use super::read_draft;
use crate::{ClosingRepository, Draft, DraftRepository, EntryInput, Result};
use domain::check_open;

/// 承認する前に内容を直す。締めた年には移せない。`others` は、科目だけを同じにする
pub fn edit_draft(
    store: &mut (impl DraftRepository + ClosingRepository + ?Sized),
    seen: &Draft,
    year: u16,
    input: &EntryInput,
    others: &[&Draft],
) -> Result<()> {
    seen.editable()?;
    let body = read_draft(year, input)?;
    if let Some(date) = body.date {
        check_open(store.closed_through()?, date.year())?;
    }
    let mut items = vec![];
    for other in others {
        items.push((*other, other.editable()?.clone().with_accounts_of(&body)));
    }
    items.push((seen, body));
    store.edit_drafts(&items)
}
