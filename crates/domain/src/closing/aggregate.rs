use crate::{Error, Result};

/// どの年まで締めたか。古い年から順に締め、新しい年から順に外す
pub struct Closings {
    /// 使い始めの年。まだ何も入っていなければ `None`
    pub start: Option<u16>,
    /// 締めている一番新しい年
    pub through: Option<u16>,
}

/// `year` 年を締めているか。`through` は、締めている一番新しい年
pub fn is_closed(through: Option<u16>, year: u16) -> bool {
    through.is_some_and(|y| year <= y)
}

/// 締めた年は変えられない
pub fn check_open(through: Option<u16>, year: u16) -> Result<()> {
    if is_closed(through, year) { Err(Error::Closed(year)) } else { Ok(()) }
}

impl Closings {
    /// 次に締める年
    pub fn next(&self) -> Option<u16> {
        self.through.map(|y| y + 1).or(self.start)
    }

    /// `this_year` は今年、`waiting` は、その年の承認待ちの数
    pub fn check_close(&self, year: u16, this_year: u16, waiting: usize) -> Result<()> {
        if self.start.is_none_or(|s| s > year) {
            return Err(Error::NothingToClose(year));
        }
        match self.next() {
            Some(y) if y > year => Err(Error::Closed(year)),
            Some(y) if y < year => Err(Error::CloseFirst(y)),
            _ if year >= this_year => Err(Error::YearNotOver(year)),
            _ if waiting > 0 => Err(Error::DraftsLeft(year, waiting)),
            _ => Ok(()),
        }
    }

    pub fn check_reopen(&self, year: u16) -> Result<()> {
        if is_closed(self.through, year) { Ok(()) } else { Err(Error::NotClosed(year)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn years_close_in_order() {
        let years = Closings { start: Some(2026), through: Some(2027) };
        assert_eq!(years.next(), Some(2028));
        assert_eq!(years.check_close(2025, 2030, 0), Err(Error::NothingToClose(2025)));
        assert_eq!(years.check_close(2027, 2030, 0), Err(Error::Closed(2027)));
        assert_eq!(years.check_close(2028, 2029, 0), Ok(()));
        assert_eq!(years.check_close(2028, 2029, 3), Err(Error::DraftsLeft(2028, 3)));
        // 年の途中では締められない
        assert_eq!(years.check_close(2028, 2028, 0), Err(Error::YearNotOver(2028)));
        assert_eq!(years.check_close(2029, 2030, 0), Err(Error::CloseFirst(2028)));
        assert_eq!(years.check_reopen(2026), Ok(()));
        assert_eq!(years.check_reopen(2028), Err(Error::NotClosed(2028)));
        let empty = Closings { start: None, through: None };
        assert_eq!(empty.check_close(2027, 2030, 0), Err(Error::NothingToClose(2027)));
    }
}
