use super::read_draft;
use crate::{ClosingRepository, Draft, DraftRepository, EntryInput, Error, Result};
use domain::check_open;
use std::ops::RangeInclusive;

/// 承認する前に内容を直す。ほかの年にも移せるが、締めた年と、`years` の外の年には移せない。`others` は、科目だけを同じにする
pub fn edit_draft(
    store: &mut (impl DraftRepository + ClosingRepository + ?Sized),
    seen: &Draft,
    year: u16,
    input: &EntryInput,
    others: &[&Draft],
    years: Option<RangeInclusive<u16>>,
) -> Result<()> {
    seen.editable()?;
    let body = read_draft(year, input)?;
    if let Some(date) = body.date {
        check_open(store.closed_through()?, date.year())?;
        if let Some(years) = years.filter(|y| !y.contains(&date.year())) {
            return Err(Error::DateOutOfReach(*years.start(), *years.end()));
        }
    }
    let mut items = vec![];
    for other in others {
        items.push((*other, other.editable()?.clone().with_accounts_of(&body)));
    }
    items.push((seen, body));
    store.edit_drafts(&items)
}
