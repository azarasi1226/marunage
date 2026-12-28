use crate::{Ledger, Result};
use domain::Stock;

impl Ledger {
    /// 年末の在庫を入れる。`80,000` を読む。空なら、入れる前に戻す
    pub fn set_stock(&mut self, year: u16, amount: &str) -> Result<()> {
        self.store.set_stock(year, Stock::read(amount)?)
    }
}
