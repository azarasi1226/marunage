use crate::{Error, Result};

/// 帳簿を残しておく年数。使い始める年は、ここまでさかのぼって選べる
const KEEP_YEARS: u16 = 7;

/// 使い始める年を変えるときの決まり
pub struct StartYear {
    /// 今の使い始めの年。まだ何も入っていなければ `None`
    pub now: Option<u16>,
    /// 一番古い仕訳の年
    pub first: Option<u16>,
    /// 締めている一番新しい年
    pub through: Option<u16>,
}

impl StartYear {
    /// 締めた年があれば変えられない。仕訳のある年より後からは始められない
    pub fn check(&self, year: u16) -> Result<()> {
        match (self.through, self.first) {
            _ if self.now == Some(year) => Ok(()),
            (Some(closed), _) => Err(Error::Closed(self.now.unwrap_or(closed))),
            (_, Some(first)) if year > first => Err(Error::StartTooLate(first)),
            _ => Ok(()),
        }
    }

    /// 選べる年。新しい順
    pub fn choices(&self, this_year: u16) -> Vec<u16> {
        let oldest = this_year.saturating_sub(KEEP_YEARS);
        let mut years: Vec<u16> = (oldest..=this_year).chain(self.now).filter(|y| self.check(*y).is_ok()).collect();
        years.sort_unstable_by(|a, b| b.cmp(a));
        years.dedup();
        years
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_never_leaves_entries_behind() {
        let years = |now, first, through| StartYear { now, first, through };
        assert_eq!(years(None, None, None).choices(2027), (2020..=2027).rev().collect::<Vec<_>>());
        assert_eq!(years(Some(2024), Some(2025), None).choices(2027), [2025, 2024, 2023, 2022, 2021, 2020]);
        assert_eq!(years(Some(2024), Some(2025), None).check(2026), Err(Error::StartTooLate(2025)));
        // 前から使っている年は、古くても残す
        assert_eq!(years(Some(2018), Some(2018), None).choices(2027), [2018]);
        // 締めたら変えられない
        assert_eq!(years(Some(2025), Some(2025), Some(2025)).choices(2027), [2025]);
        assert_eq!(years(Some(2025), Some(2025), Some(2026)).check(2022), Err(Error::Closed(2025)));
    }
}
