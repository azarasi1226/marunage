use super::{DraftView, read_ai_draft};
use crate::{AccountRepository, ClosingRepository, DraftRepository, EntryInput, Result};
use domain::check_year;

/// AIが、出した案を直す。`only` があれば、その年の案だけを、その年の中で直せる
pub fn fix_draft(
    store: &mut (impl DraftRepository + ClosingRepository + AccountRepository + ?Sized),
    only: Option<u16>,
    seen: &DraftView,
    year: u16,
    input: &EntryInput,
) -> Result<()> {
    let body = read_ai_draft(&store.accounts()?, year, input)?;
    if let Some(only) = only {
        check_year(only, seen.year)?;
        if let Some(date) = body.date {
            check_year(only, date.year())?;
        }
    }
    super::edit_draft(store, &seen.draft, year, input, &[], None)
}
