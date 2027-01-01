use crate::{Account, AccountId, Amount, Date, EntryBody, Error, Line, Partner, Result, Side, Summary, find_account};

/// 下書きの行。科目も金額も未定でよい
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftLine {
    pub side: Side,
    pub account_id: Option<AccountId>,
    pub amount: Option<Amount>,
}

/// 下書きの行の場所。借方か貸方の、上から何番目か
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    pub side: Side,
    /// 0から数える
    pub nth: usize,
}

/// 下書きの内容。空欄や貸借の不一致があってもよい
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftBody {
    pub date: Option<Date>,
    pub summary: Option<Summary>,
    pub partner: Option<Partner>,
    pub lines: Vec<DraftLine>,
}

impl DraftBody {
    /// 帳簿に入れられる形にする。足りないものがあれば理由を返す
    pub fn complete(&self) -> Result<EntryBody> {
        // 金額より先に、科目を選んでいないことを知らせる
        if self.lines.iter().any(|l| l.account_id.is_none()) {
            return Err(Error::NoAccount);
        }
        let lines = self
            .lines
            .iter()
            .map(|l| {
                let account_id = l.account_id.ok_or(Error::NoAccount)?;
                Ok(Line::new(l.side, account_id, l.amount.ok_or(Error::BadAmount)?))
            })
            .collect::<Result<_>>()?;
        let date = self.date.ok_or(Error::BadDate)?;
        let summary = self.summary.clone().ok_or(Error::EmptySummary)?;
        EntryBody::new(date, summary, self.partner.clone(), lines)
    }

    /// 摘要。決まっていなければ空
    pub fn summary(&self) -> &str {
        self.summary.as_ref().map_or("", Summary::as_str)
    }

    /// 取引先。なければ空
    pub fn partner(&self) -> &str {
        self.partner.as_ref().map_or("", Partner::as_str)
    }

    /// 決まっていない科目を入れる。反対側と同じ科目は入れられない
    pub fn choose(mut self, spot: Spot, account: AccountId) -> Result<Self> {
        if let Some(line) = self.line(spot) {
            line.account_id.get_or_insert(account);
        }
        self.check_sides()?;
        Ok(self)
    }

    /// 決まっていない金額を入れる。`spot` がなければ、決まっていない行の全部に入れる
    pub fn fill(mut self, spot: Option<Spot>, amount: Amount) -> Self {
        match spot {
            Some(spot) => {
                if let Some(line) = self.line(spot) {
                    line.amount.get_or_insert(amount);
                }
            }
            None => self.lines.iter_mut().for_each(|l| {
                l.amount.get_or_insert(amount);
            }),
        }
        self
    }

    fn line(&mut self, spot: Spot) -> Option<&mut DraftLine> {
        self.lines.iter_mut().filter(|l| l.side == spot.side).nth(spot.nth)
    }

    /// 借方と貸方に同じ科目がないか。決まっていない科目は見ない
    pub fn check_sides(&self) -> Result<()> {
        let on = |side| self.lines.iter().filter(move |l| l.side == side).filter_map(|l| l.account_id);
        if on(Side::Debit).any(|id| on(Side::Credit).any(|other| id == other)) {
            return Err(Error::SameSides);
        }
        Ok(())
    }

    /// 空いた科目があるなら、お金の側は決まっているか。何に使ったかは空いていてよいが、何で払ったかは要る
    pub fn check_payment(&self, accounts: &[Account]) -> Result<()> {
        let known = |l: &DraftLine| {
            let account = l.account_id.and_then(|id| find_account(accounts, id).ok());
            account.is_some_and(|a| a.moves_money(l.side))
        };
        let blank = self.lines.iter().any(|l| l.account_id.is_none());
        if blank && !self.lines.iter().any(known) { Err(Error::NoPayment) } else { Ok(()) }
    }

    /// 借方と貸方に、科目が1つずつか
    pub fn is_simple(&self) -> bool {
        matches!(&self.lines[..], [a, b] if a.side != b.side)
    }

    /// 金額はそのままで、科目だけを `other` にそろえる。科目が1つずつのものどうしに限る
    pub fn with_accounts_of(mut self, other: &Self) -> Self {
        if self.is_simple() && other.is_simple() {
            for l in &mut self.lines {
                l.account_id = other.lines.iter().find(|o| o.side == l.side).map_or(l.account_id, |o| o.account_id);
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::sample::account;

    #[test]
    fn blanks_are_filled_without_touching_the_rest() {
        let amount = |n| Some(Amount::new(n).unwrap());
        let line = |side, id, amount| DraftLine { side, account_id: AccountId::new(id), amount };
        let body =
            |lines| DraftBody { date: Date::new(2027, 6, 13).ok(), summary: Summary::cut("a"), partner: None, lines };
        let blank = body(vec![line(Side::Debit, 0, None), line(Side::Credit, 2, None)]);
        assert_eq!(blank.complete(), Err(Error::NoAccount));
        let spot = |side, nth| Spot { side, nth };
        // 反対側と同じ科目は選べない
        assert_eq!(blank.clone().choose(spot(Side::Debit, 0), account(2)), Err(Error::SameSides));
        let chosen = blank.choose(spot(Side::Debit, 0), account(1)).unwrap();
        assert_eq!(chosen.complete(), Err(Error::BadAmount));
        let done = chosen.fill(None, Amount::new(500).unwrap());
        assert!(done.complete().is_ok());

        let other = body(vec![line(Side::Credit, 7, amount(3)), line(Side::Debit, 5, amount(3))]);
        let same = done.clone().with_accounts_of(&other);
        assert_eq!(same.lines, [line(Side::Debit, 5, amount(500)), line(Side::Credit, 7, amount(500))]);
        let split = body(vec![
            line(Side::Debit, 5, amount(1)),
            line(Side::Debit, 6, amount(2)),
            line(Side::Credit, 7, amount(3)),
        ]);
        assert_eq!(done.clone().with_accounts_of(&split), done);

        // 科目が3つ以上なら、選んだ行だけに入る
        let blank =
            body(vec![line(Side::Debit, 0, amount(1)), line(Side::Debit, 0, None), line(Side::Credit, 7, amount(3))]);
        let second = spot(Side::Debit, 1);
        let one = blank.choose(second, account(6)).unwrap().fill(Some(second), Amount::new(2).unwrap());
        assert_eq!(one.lines[..2], [line(Side::Debit, 0, amount(1)), line(Side::Debit, 6, amount(2))]);
    }
}
