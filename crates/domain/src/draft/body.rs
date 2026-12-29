use crate::{AccountId, Amount, Date, EntryBody, Error, Line, Partner, Result, Side, Summary};

/// 下書きの行。科目も金額も未定でよい
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftLine {
    pub side: Side,
    pub account_id: Option<AccountId>,
    pub amount: Option<Amount>,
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

    /// 決まっていない科目を入れる
    pub fn choose(mut self, account: impl Fn(Side) -> AccountId) -> Self {
        self.lines.iter_mut().filter(|l| l.account_id.is_none()).for_each(|l| l.account_id = Some(account(l.side)));
        self
    }

    /// 決まっていない金額を入れる
    pub fn fill(mut self, amount: Amount) -> Self {
        self.lines.iter_mut().filter(|l| l.amount.is_none()).for_each(|l| l.amount = Some(amount));
        self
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
        let chosen = blank.choose(|side| if side == Side::Debit { account(1) } else { account(9) });
        assert_eq!(chosen.complete(), Err(Error::BadAmount));
        let done = chosen.fill(Amount::new(500).unwrap());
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
    }
}
