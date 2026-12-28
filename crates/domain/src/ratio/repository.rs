use super::Ratio;
use crate::Result;

pub trait RatioRepository {
    /// その年に効いている割合。その年に決めていなければ、前の年のものを引き継ぐ
    fn ratios(&self, year: u16) -> Result<Vec<Ratio>>;
    /// 締めた年なら [`crate::Error::Closed`]
    fn set_ratio(&mut self, year: u16, ratio: Ratio) -> Result<()>;
}
