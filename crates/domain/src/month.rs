use crate::{Date, Error, Result};
use std::fmt;

/// ある年のある月
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month(i32);

impl Month {
    pub fn new(year: u16, month: u8) -> Result<Self> {
        Date::new(year, month, 1).map(Self::of)
    }

    pub fn of(date: Date) -> Self {
        Self(i32::from(date.year()) * 12 + i32::from(date.month()) - 1)
    }

    pub fn year(self) -> u16 {
        self.0.div_euclid(12) as u16
    }

    /// 1から12
    pub fn number(self) -> u8 {
        self.0.rem_euclid(12) as u8 + 1
    }

    /// `n` か月あと。負なら前
    pub(crate) fn plus(self, n: i32) -> Self {
        Self(self.0 + n)
    }

    /// 何か月離れているか
    pub(crate) fn since(self, other: Self) -> i32 {
        self.0 - other.0
    }

    /// その月の `day` 日。ない日なら月末
    pub fn day(self, day: u8) -> Result<Date> {
        (28..=day).rev().chain([day]).find_map(|d| Date::new(self.year(), self.number(), d).ok()).ok_or(Error::BadDate)
    }
}

/// `2027-06` の形
impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year(), self.number())
    }
}

/// `2027-06` の形だけを読む
impl std::str::FromStr for Month {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        format!("{s}-01").parse().map(Self::of)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_go_over_the_year() {
        let month: Month = "2027-12".parse().unwrap();
        assert_eq!(month.plus(2).to_string(), "2028-02");
        assert_eq!(month.plus(2).since(month), 2);
        assert_eq!(month.plus(2).day(31).unwrap().to_string(), "2028-02-29");
        assert_eq!(month.day(5).unwrap().to_string(), "2027-12-05");
        assert!("2027-13".parse::<Month>().is_err());
        assert!(Month::new(2027, 0).is_err());
    }
}
