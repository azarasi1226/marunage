//! 帳簿の決まり。画面もデータベースも知らない。
use std::fmt;

mod books;
pub use books::{Balances, Kind, Role, carry_over, private_share};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    BadDate,
    BadAmount,
    EmptySummary,
    MissingSide,
    /// 借方と貸方に同じ科目がある
    SameAccount,
    Unbalanced {
        debit: i64,
        credit: i64,
    },
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadDate => write!(f, "日付を確かめてください(例: 6/13)"),
            Self::BadAmount => write!(f, "金額は1円以上の整数で入れてください"),
            Self::EmptySummary => write!(f, "摘要を入れてください"),
            Self::MissingSide => write!(f, "借方と貸方の両方が必要です"),
            Self::SameAccount => write!(f, "借方と貸方に同じ科目があります"),
            Self::Unbalanced { debit, credit } => {
                write!(f, "借方{debit}円と貸方{credit}円が合いません")
            }
        }
    }
}
impl std::error::Error for DomainError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, DomainError> {
        let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let last = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return Err(DomainError::BadDate),
        };
        if !(1900..=9999).contains(&year) || !(1..=last).contains(&day) {
            return Err(DomainError::BadDate);
        }
        Ok(Self { year, month, day })
    }
    pub fn year(self) -> u16 {
        self.year
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// `2027-06-13` の形だけを読む
impl std::str::FromStr for Date {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, DomainError> {
        let mut parts = s.split('-').map(|p| p.parse::<u16>().map_err(|_| DomainError::BadDate));
        let mut next = || parts.next().unwrap_or(Err(DomainError::BadDate));
        let small = |n: u16| u8::try_from(n).map_err(|_| DomainError::BadDate);
        let date = Self::new(next()?, small(next()?)?, small(next()?)?)?;
        if date.to_string() == s { Ok(date) } else { Err(DomainError::BadDate) }
    }
}

/// 1円以上の金額
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Amount(i64);

impl Amount {
    pub const MAX: i64 = 999_999_999_999;
    pub fn new(yen: i64) -> Result<Self, DomainError> {
        if (1..=Self::MAX).contains(&yen) { Ok(Self(yen)) } else { Err(DomainError::BadAmount) }
    }
    pub fn yen(self) -> i64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub side: Side,
    pub account_id: i64,
    pub amount: Amount,
}

/// 決まりを満たした仕訳の内容。`new` を通らないと作れない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryBody {
    date: Date,
    summary: String,
    partner: Option<String>,
    lines: Vec<Line>,
}

impl EntryBody {
    pub fn new(date: Date, summary: &str, partner: &str, lines: Vec<Line>) -> Result<Self, DomainError> {
        let summary = summary.trim();
        if summary.is_empty() {
            return Err(DomainError::EmptySummary);
        }
        let sum = |side| lines.iter().filter(|l| l.side == side).map(|l| l.amount.yen()).sum::<i64>();
        let (debit, credit) = (sum(Side::Debit), sum(Side::Credit));
        if debit == 0 || credit == 0 {
            return Err(DomainError::MissingSide);
        }
        if debit != credit {
            return Err(DomainError::Unbalanced { debit, credit });
        }
        let on = |side| lines.iter().filter(move |l| l.side == side).map(|l| l.account_id);
        if on(Side::Debit).any(|id| on(Side::Credit).any(|other| id == other)) {
            return Err(DomainError::SameAccount);
        }
        let partner = Some(partner.trim()).filter(|p| !p.is_empty()).map(str::to_owned);
        Ok(Self { date, summary: summary.to_owned(), partner, lines })
    }
    pub fn date(&self) -> Date {
        self.date
    }
    pub fn summary(&self) -> &str {
        &self.summary
    }
    pub fn partner(&self) -> Option<&str> {
        self.partner.as_deref()
    }
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
}

/// 下書きの行。金額は未定でもよい
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftLine {
    pub side: Side,
    pub account_id: i64,
    pub amount: Option<Amount>,
}

/// 下書きの内容。空欄や貸借の不一致があってもよい
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftBody {
    pub date: Option<Date>,
    pub summary: String,
    pub partner: String,
    pub lines: Vec<DraftLine>,
}

impl DraftBody {
    /// 帳簿に入れられる形にする。足りないものがあれば理由を返す
    pub fn complete(&self) -> Result<EntryBody, DomainError> {
        let lines = self
            .lines
            .iter()
            .map(|l| {
                let amount = l.amount.ok_or(DomainError::BadAmount)?;
                Ok(Line { side: l.side, account_id: l.account_id, amount })
            })
            .collect::<Result<_, _>>()?;
        EntryBody::new(self.date.ok_or(DomainError::BadDate)?, &self.summary, &self.partner, lines)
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
    fn entry_must_balance() {
        let line = |side, yen| Line { side, account_id: side as i64, amount: Amount::new(yen).unwrap() };
        let make = |lines| EntryBody::new(Date::new(2027, 6, 13).unwrap(), "電気代", " ", lines);
        assert_eq!(make(vec![line(Side::Debit, 5)]), Err(DomainError::MissingSide));
        assert_eq!(
            make(vec![line(Side::Debit, 5), line(Side::Credit, 4)]),
            Err(DomainError::Unbalanced { debit: 5, credit: 4 })
        );
        let ok = make(vec![line(Side::Debit, 5), line(Side::Credit, 3), line(Side::Credit, 2)]).unwrap();
        assert_eq!(ok.partner(), None);
        assert_eq!(Amount::new(0), Err(DomainError::BadAmount));
    }
}
