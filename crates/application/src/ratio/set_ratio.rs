use crate::{AccountId, AccountRepository, RatioRepository, Result};
use domain::{BusinessRatio, find_account};

/// `percent` は仕事で使う割合。`35`、`33.3%` を読む。100なら按分しない
pub fn set_ratio(
    store: &mut (impl AccountRepository + RatioRepository + ?Sized),
    year: u16,
    account_id: AccountId,
    percent: &str,
) -> Result<()> {
    find_account(&store.accounts()?, account_id)?.check_ratio()?;
    store.set_ratio(year, (account_id, BusinessRatio::read(percent)?))
}
