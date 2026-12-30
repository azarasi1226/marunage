use crate::{AccountId, AccountRepository, Draft, DraftRepository, Result, Side, Standard};
use domain::standard_id;

/// 決まっていない科目を選ぶ。`None` なら、事業と関係ないお金として事業主貸か事業主借にする
pub fn choose_account(
    store: &mut (impl DraftRepository + AccountRepository + ?Sized),
    seen: &[&Draft],
    account_id: Option<AccountId>,
) -> Result<()> {
    let accounts = store.accounts()?;
    let (draw, loan) = (standard_id(&accounts, Standard::OwnerDraw)?, standard_id(&accounts, Standard::OwnerLoan)?);
    let private = |side| if side == Side::Debit { draw } else { loan };
    let choose = |d: &Draft| Ok(d.editable()?.clone().choose(|side| account_id.unwrap_or_else(|| private(side))));
    let items = seen.iter().map(|d| Ok((*d, choose(d)?))).collect::<Result<Vec<_>>>()?;
    store.edit_drafts(&items)
}
