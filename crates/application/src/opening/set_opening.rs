use super::Opening;
use crate::{AccountRepository, EntryRepository, Error, OpeningRepository, Result};
use domain::OpeningBalance;

/// 使い始めの残高を決める。元入金は差額から計算する。空欄と0円の科目は除く
pub fn set_opening(
    store: &mut (impl AccountRepository + OpeningRepository + EntryRepository + ?Sized),
    input: &Opening,
) -> Result<()> {
    let balance = OpeningBalance::new(input.year, &input.read()?, &store.accounts()?)?;
    let old = store.opening()?;
    if old.as_ref().map_or(0, |e| e.rev) != input.rev {
        return Err(Error::Conflict);
    }
    match balance.revision(old.as_ref())? {
        Some(revision) => store.append(revision).map(|_| ()),
        None => Ok(()),
    }
}
