//! 家事按分の割合。
use crate::{Error, Result, text::half_width};
use std::fmt;

/// 科目の番号と、仕事で使う割合
pub type Ratio = (i64, BusinessRatio);

pub trait RatioRepository {
    /// その年に効いている割合。その年に決めていなければ、前の年のものを引き継ぐ
    fn ratios(&self, year: u16) -> Result<Vec<Ratio>>;
    /// 締めた年なら [`crate::Error::Closed`]
    fn set_ratio(&mut self, year: u16, ratio: Ratio) -> Result<()>;
}

/// 仕事で使う割合。0%から100%まで、0.01%きざみ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusinessRatio(u16);

impl BusinessRatio {
    /// 35%なら3500
    pub fn from_bp(bp: u16) -> Result<Self> {
        if bp <= 10_000 { Ok(Self(bp)) } else { Err(Error::BadPercent) }
    }

    /// `35`、`33.3%` を読む
    pub fn read(s: &str) -> Result<Self> {
        let s = half_width(s);
        let s = s.trim_end_matches('%').trim();
        let (whole, part) = s.split_once('.').unwrap_or((s, "0"));
        let digits = |t: &str, max: usize| !t.is_empty() && t.len() <= max && t.bytes().all(|b| b.is_ascii_digit());
        if !digits(whole, 3) || !digits(part, 2) {
            return Err(Error::BadPercent);
        }
        let read = |t: &str| t.parse::<u16>().map_err(|_| Error::BadPercent);
        // 100以下を確かめてから掛ける
        let bp = u32::from(read(whole)?) * 100 + u32::from(read(&format!("{part:0<2}"))?);
        Self::from_bp(u16::try_from(bp).map_err(|_| Error::BadPercent)?)
    }

    pub fn bp(self) -> u16 {
        self.0
    }

    /// 100%なら按分しない
    pub fn is_full(self) -> bool {
        self.0 == 10_000
    }

    /// 残りの、私用の割合
    pub fn rest(self) -> Self {
        Self(10_000 - self.0)
    }

    /// 費用のうち、経費にならない私用分。
    /// 割り切れないときは、経費にする側の1円未満を切り捨てる
    pub fn private_part(self, total: i64) -> i64 {
        let business = i128::from(total.abs()) * i128::from(self.0) / 10_000;
        let private = total.abs() - business as i64;
        if total < 0 { -private } else { private }
    }
}

/// `35`、`33.3` の形
impl fmt::Display for BusinessRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = format!("{}.{:02}", self.0 / 100, self.0 % 100);
        f.write_str(text.trim_end_matches('0').trim_end_matches('.'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_shows_percent() {
        for (s, bp, shown) in [
            ("35", 3500, "35"),
            ("35%", 3500, "35"),
            ("33.3", 3330, "33.3"),
            ("33.33%", 3333, "33.33"),
            ("０", 0, "0"),
            ("100", 10_000, "100"),
        ] {
            let ratio = BusinessRatio::read(s).unwrap();
            assert_eq!((ratio.bp(), ratio.to_string().as_str()), (bp, shown), "{s}");
        }
        for s in ["", "%", "101", "100.01", "-5", "3.333", "a", "1.", "999"] {
            assert_eq!(BusinessRatio::read(s), Err(Error::BadPercent), "{s}");
        }
    }

    #[test]
    fn private_part_rounds_against_the_expense() {
        let part = |bp, total| BusinessRatio::from_bp(bp).unwrap().private_part(total);
        assert_eq!(part(3500, 480_000), 312_000);
        assert_eq!(part(3500, 101), 66); // 経費は35.35円ではなく35円
        assert_eq!(part(3500, -101), -66); // 返金のほうが多い年
        assert_eq!(part(10_000, 100), 0);
        assert_eq!(part(0, 100), 100);
    }
}
