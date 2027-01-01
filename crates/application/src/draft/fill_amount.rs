use crate::{Draft, DraftRepository, Result};
use domain::{Amount, Spot};

/// 決まっていない金額を入れる。`spot` がなければ、決まっていない行の全部に入れる
pub fn fill_amount(drafts: &mut dyn DraftRepository, seen: &Draft, spot: Option<Spot>, amount: &str) -> Result<()> {
    let body = seen.editable()?.clone().fill(spot, Amount::read(amount)?);
    drafts.edit_drafts(&[(seen, body)])
}
