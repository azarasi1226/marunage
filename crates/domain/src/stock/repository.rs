use super::Stock;
use crate::Result;

pub trait StockRepository {
    /// その年の年末の在庫。まだ数えていなければ `None`
    fn stock(&self, year: u16) -> Result<Option<Stock>>;
    /// 締めた年なら [`crate::Error::Closed`]
    fn set_stock(&mut self, year: u16, stock: Option<Stock>) -> Result<()>;
}
