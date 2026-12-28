use super::AccountInput;
use crate::{Error, Ledger, Result};

impl Ledger {
    /// 次から選ぶときに出す。検索で見つけた科目を使ったときに呼ぶ
    pub fn show_account(&mut self, id: i64) -> Result<()> {
        let a = self.repo.accounts()?.into_iter().find(|a| a.id == id).ok_or(Error::UnknownAccount)?;
        if a.shown {
            return Ok(());
        }
        self.change_account(id, &AccountInput { name: a.name, place: a.place, shown: true })
    }
}
