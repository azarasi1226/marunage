//! 年末の在庫。
use crate::{Amount, Error, Result, amount::read_digits};

mod repository;
pub use repository::StockRepository;

/// 12月31日に売れ残っていた商品の、仕入れた金額。0円もある
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stock(i64);

impl Stock {
    pub fn new(yen: i64) -> Result<Self> {
        if (0..=Amount::MAX).contains(&yen) { Ok(Self(yen)) } else { Err(Error::BadStock) }
    }

    /// `80,000` を読む。空なら、まだ数えていない
    pub fn read(s: &str) -> Result<Option<Self>> {
        if s.trim().is_empty() {
            return Ok(None);
        }
        Self::new(read_digits(s).ok_or(Error::BadStock)?).map(Some)
    }

    pub fn yen(self) -> i64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_not_the_same_as_blank() {
        let read = |s| Stock::read(s).map(|n| n.map(Stock::yen));
        assert_eq!(read(" "), Ok(None));
        assert_eq!(read("0"), Ok(Some(0)));
        assert_eq!(read("８０,０００円"), Ok(Some(80_000)));
        for s in ["-1", "1.5", "x", "円", "9999999999999"] {
            assert_eq!(read(s), Err(Error::BadStock), "{s}");
        }
    }
}
