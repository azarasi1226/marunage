use super::chart;
use crate::{AccountId, AccountRepository, Result};
use domain::find_account;

/// 次から選ぶときに出す。検索で見つけた科目を使ったときに呼ぶ
pub fn show_account(accounts: &mut dyn AccountRepository, id: AccountId) -> Result<()> {
    let chart = chart(accounts)?;
    let a = find_account(&chart.accounts, id)?;
    if a.shown {
        return Ok(());
    }
    accounts.save_account(&chart.change(id, &a.name, a.place, true)?)
}
