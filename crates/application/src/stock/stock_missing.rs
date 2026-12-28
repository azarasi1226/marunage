use crate::{Ledger, Result};

impl Ledger {
    /// 仕入れや年初の在庫があるのに、年末の在庫をまだ入れていないか
    pub fn stock_missing(&self, year: u16) -> Result<bool> {
        let profit = self.books(year)?.profit_statement(&self.places()?);
        Ok(profit.uses_stock && self.store.stock(year)?.is_none())
    }
}
