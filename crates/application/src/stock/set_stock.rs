use crate::{Result, StockRepository};
use domain::Stock;

/// 年末の在庫を入れる。`80,000` を読む。空なら、入れる前に戻す
pub fn set_stock(stocks: &mut dyn StockRepository, year: u16, amount: &str) -> Result<()> {
    stocks.set_stock(year, Stock::read(amount)?)
}
