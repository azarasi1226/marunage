use crate::{Ledger, Result};
use domain::find_account;

impl Ledger {
    /// 次から選ぶときに出す。検索で見つけた科目を使ったときに呼ぶ
    pub fn show_account(&mut self, id: i64) -> Result<()> {
        let chart = self.chart()?;
        let a = find_account(&chart.accounts, id)?;
        if a.shown {
            return Ok(());
        }
        self.store.save_account(&chart.change(id, &a.name, a.place, true)?).map(|_| ())
    }
}
