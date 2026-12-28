use super::Opening;
use crate::{Ledger, Result};
use domain::OpeningBalance;

impl Ledger {
    /// 入力の途中の開始残高から計算した元入金。読めない金額があれば `None`
    pub fn opening_capital(&self, input: &Opening) -> Result<Option<i64>> {
        let Ok(items) = input.read() else { return Ok(None) };
        Ok(Some(OpeningBalance::new(input.year, &items, &self.store.accounts()?)?.capital()))
    }
}
