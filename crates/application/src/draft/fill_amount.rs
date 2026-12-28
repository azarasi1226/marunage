use crate::{Draft, DraftRepository, Result};
use domain::Amount;

/// 決まっていない金額を入れる
pub fn fill_amount(drafts: &mut dyn DraftRepository, seen: &Draft, amount: &str) -> Result<()> {
    let body = seen.editable()?.clone().fill(Amount::read(amount)?);
    drafts.edit_drafts(&[(seen, body)])
}
