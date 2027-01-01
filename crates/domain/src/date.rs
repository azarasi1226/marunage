use crate::{Error, Result, text::half_width};
use std::fmt;

/// 実在する日付
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self> {
        let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let last = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return Err(Error::BadDate),
        };
        if !(1900..=9999).contains(&year) || !(1..=last).contains(&day) {
            return Err(Error::BadDate);
        }
        Ok(Self { year, month, day })
    }
    pub fn year(self) -> u16 {
        self.year
    }
    pub fn month(self) -> u8 {
        self.month
    }
    pub fn day(self) -> u8 {
        self.day
    }

    /// 2つの日が何日離れているかを、引き算で出すための通し番号
    pub(crate) fn number(self) -> i64 {
        // 3月を年の始まりにすると、うるう日が年の最後に来る
        let (month, day) = (i64::from(self.month), i64::from(self.day));
        let year = i64::from(self.year) - i64::from(month < 3);
        365 * year + year / 4 - year / 100 + year / 400 + (153 * ((month + 9) % 12) + 2) / 5 + day
    }

    /// その年の日付か。仕訳は、開いている年の分だけを入れられる
    pub fn check_year(self, year: u16) -> Result<()> {
        if self.year == year { Ok(()) } else { Err(Error::DateOutside(year)) }
    }

    /// `2027-06-13`、`6/13`、`0613` を読む。年がなければ会計年度を使う
    pub fn read(s: &str, year: u16) -> Result<Self> {
        let s = half_width(s);
        let num = |t: &str| t.parse::<u16>().map_err(|_| Error::BadDate);
        let small = |t: &str| t.parse::<u8>().map_err(|_| Error::BadDate);
        let parts: Vec<_> = s.split(['/', '-', '.']).collect();
        match parts[..] {
            [y, m, d] => Self::new(num(y)?, small(m)?, small(d)?),
            [m, d] => Self::new(year, small(m)?, small(d)?),
            [md] if md.len() == 4 && md.is_ascii() => Self::new(year, small(&md[..2])?, small(&md[2..])?),
            _ => Err(Error::BadDate),
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// `2027-06-13` の形だけを読む
impl std::str::FromStr for Date {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut parts = s.split('-').map(|p| p.parse::<u16>().map_err(|_| Error::BadDate));
        let mut next = || parts.next().unwrap_or(Err(Error::BadDate));
        let small = |n: u16| u8::try_from(n).map_err(|_| Error::BadDate);
        let date = Self::new(next()?, small(next()?)?, small(next()?)?)?;
        if date.to_string() == s { Ok(date) } else { Err(Error::BadDate) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_must_exist() {
        assert!(Date::new(2028, 2, 29).is_ok());
        assert!(Date::new(2027, 2, 29).is_err());
        assert!(Date::new(2027, 13, 1).is_err());
        assert!(Date::new(2027, 4, 0).is_err());
    }

    #[test]
    fn date_belongs_to_one_year() {
        assert_eq!(Date::new(2027, 6, 13).unwrap().check_year(2027), Ok(()));
        for year in [2026, 2072] {
            assert_eq!(Date::new(year, 6, 13).unwrap().check_year(2027), Err(Error::DateOutside(2027)));
        }
    }

    #[test]
    fn numbers_go_up_by_one_a_day() {
        let mut last = Date::new(2027, 12, 31).unwrap().number();
        for (month, day) in (1..=12).flat_map(|m| (1..=31).map(move |d| (m, d))) {
            if let Ok(date) = Date::new(2028, month, day) {
                assert_eq!(date.number(), last + 1, "{date}");
                last += 1;
            }
        }
        assert_eq!(Date::new(2029, 1, 1).unwrap().number(), last + 1);
    }

    #[test]
    fn reads_what_people_type() {
        for s in ["2027-06-13", "6/13", "0613", "６／１３", " 6.13 "] {
            assert_eq!(Date::read(s, 2027).unwrap().to_string(), "2027-06-13", "{s}");
        }
        for s in ["", "13", "2/30", "あああ", "6/13/1/1"] {
            assert!(Date::read(s, 2027).is_err(), "{s}");
        }
    }
}
