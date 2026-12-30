use super::{Opening, start};
use crate::{
    AccountRepository, ClosingRepository, EntryRepository, Error, FirstYearQueryService, OpeningRepository, Result,
};
use domain::OpeningBalance;

/// 使い始める年と、その残高を決める。元入金は差額から計算する。空欄と0円の科目は除く
pub fn set_opening(
    store: &mut (
             impl AccountRepository
             + OpeningRepository
             + EntryRepository
             + FirstYearQueryService
             + ClosingRepository
             + ?Sized
         ),
    input: &Opening,
) -> Result<()> {
    let balance = OpeningBalance::new(input.year, &input.read()?, &store.accounts()?)?;
    let old = store.opening()?;
    if old.as_ref().map(|e| e.rev) != input.rev {
        return Err(Error::Conflict);
    }
    start(store)?.check(input.year)?;
    if let Some(revision) = balance.revision(old.as_ref())? {
        store.append(revision)?;
    }
    store.choose_start(input.year)
}
