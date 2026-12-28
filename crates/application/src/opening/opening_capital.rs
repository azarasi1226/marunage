use super::{Opening, blank};
use crate::{Error, Ledger, Result, text::parse_amount};

impl Ledger {
    /// 入力の途中の開始残高から計算した元入金。読めない金額があれば `None`
    pub fn opening_capital(&self, input: &Opening) -> Result<Option<i64>> {
        let accounts = self.repo.accounts()?;
        let mut sum = 0;
        for (id, text) in input.items.iter().filter(|i| !blank(&i.1)) {
            let Ok(amount) = parse_amount(text) else { return Ok(None) };
            let account = accounts.iter().find(|a| a.id == *id).ok_or(Error::UnknownAccount)?;
            sum += account.kind.sign() * amount.yen();
        }
        Ok(Some(sum))
    }
}
