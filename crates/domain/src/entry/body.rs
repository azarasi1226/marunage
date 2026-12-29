use super::{Line, Side};
use crate::{Balances, Date, Error, Partner, Result, Summary};

/// 決まりを満たした仕訳の内容。`new` を通らないと作れない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryBody {
    date: Date,
    summary: Summary,
    partner: Option<Partner>,
    lines: Vec<Line>,
}

impl EntryBody {
    pub fn new(date: Date, summary: Summary, partner: Option<Partner>, lines: Vec<Line>) -> Result<Self> {
        let sum = |side| lines.iter().filter(|l| l.side() == side).map(|l| l.amount().yen()).sum::<i64>();
        let (debit, credit) = (sum(Side::Debit), sum(Side::Credit));
        if debit == 0 || credit == 0 {
            return Err(Error::MissingSide);
        }
        if debit != credit {
            return Err(Error::Unbalanced { debit, credit });
        }
        let on = |side| lines.iter().filter(move |l| l.side() == side).map(|l| l.account_id());
        if on(Side::Debit).any(|id| on(Side::Credit).any(|other| id == other)) {
            return Err(Error::SameSides);
        }
        Ok(Self { date, summary, partner, lines })
    }

    /// 摘要だけを変える
    pub fn with_summary(self, summary: Summary) -> Self {
        Self { summary, ..self }
    }

    /// 科目ごとの「借方 − 貸方」
    pub fn balances(&self) -> Balances {
        let mut balances = Balances::new();
        for l in &self.lines {
            *balances.entry(l.account_id()).or_default() += l.side().sign() * l.amount().yen();
        }
        balances
    }

    pub fn date(&self) -> Date {
        self.date
    }
    pub fn summary(&self) -> &str {
        self.summary.as_str()
    }
    pub fn partner(&self) -> Option<&str> {
        self.partner.as_ref().map(Partner::as_str)
    }
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Amount;

    #[test]
    fn entry_must_balance() {
        let line = |side, id, yen| Line::new(side, id, Amount::new(yen).unwrap()).unwrap();
        let (debit, credit) = (|yen| line(Side::Debit, 1, yen), |yen| line(Side::Credit, 2, yen));
        let make =
            |lines| EntryBody::new(Date::new(2027, 6, 13).unwrap(), Summary::new("電気代").unwrap(), None, lines);
        assert_eq!(make(vec![debit(5)]), Err(Error::MissingSide));
        assert_eq!(make(vec![debit(5), credit(4)]), Err(Error::Unbalanced { debit: 5, credit: 4 }));
        assert_eq!(make(vec![debit(5), line(Side::Credit, 1, 5)]), Err(Error::SameSides));
        assert!(make(vec![debit(5), credit(3), credit(2)]).is_ok());
        assert_eq!(Line::new(Side::Debit, 0, Amount::new(5).unwrap()), Err(Error::NoAccount));
    }
}
