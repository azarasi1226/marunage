use crate::{AccountId, Draft, DraftRepository, Result};

/// 決まっていない科目を、選んだ科目にする
pub fn choose_account(drafts: &mut dyn DraftRepository, seen: &[&Draft], account_id: AccountId) -> Result<()> {
    let choose = |d: &Draft| Ok(d.editable()?.clone().choose(account_id));
    let items = seen.iter().map(|d| Ok((*d, choose(d)?))).collect::<Result<Vec<_>>>()?;
    drafts.edit_drafts(&items)
}
