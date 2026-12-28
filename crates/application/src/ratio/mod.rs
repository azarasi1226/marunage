//! 家事按分の割合。
use crate::Result;

mod ratios;
mod set_ratio;

/// 科目の番号と、仕事で使う割合(35%なら3500)
pub type Ratio = (i64, u16);

pub trait RatioRepository {
    /// その年に効いている割合。その年に決めていなければ、前の年のものを引き継ぐ
    fn ratios(&self, year: u16) -> Result<Vec<Ratio>>;
    /// 締めた年なら [`crate::Error::Closed`]
    fn set_ratio(&mut self, year: u16, ratio: Ratio) -> Result<()>;
}
