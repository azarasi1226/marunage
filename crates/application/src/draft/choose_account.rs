use crate::{AccountId, Draft, DraftRepository, Result};
use domain::Spot;

/// 決まっていない科目を、選んだ科目にする
pub fn choose_account(
    drafts: &mut dyn DraftRepository,
    seen: &[&Draft],
    spot: Spot,
    account_id: AccountId,
) -> Result<()> {
    let choose = |d: &Draft| d.editable()?.clone().choose(spot, account_id);
    let items = seen.iter().map(|d| Ok((*d, choose(d)?))).collect::<Result<Vec<_>>>()?;
    drafts.edit_drafts(&items)
}
