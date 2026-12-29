//! 下書き。AIが案を作り、人が承認すると仕訳になる。
use crate::{
    AccountId, Action, Amount, Date, EntryBody, EntryNo, Error, Line, Partner, Reason, Result, Rev, Revision, Side,
    Summary, Title,
};
use std::collections::HashSet;

mod repository;
pub use repository::DraftRepository;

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

/// 日付がこの日数まで離れていても、二重かもしれないとみなす。
/// 明細の日付は、買った日や引き落とし日より少し遅れることがある
pub const TWIN_DAYS: i64 = 3;

/// 保存する下書き
pub struct NewDraft {
    action: Action,
    /// 直す仕訳の番号と版。追加なら `None`
    target: Option<(EntryNo, Rev)>,
    /// 削除のときだけ `None`
    body: Option<DraftBody>,
    reason: Reason,
    /// もとになった明細の行
    item: Option<i64>,
}

impl NewDraft {
    pub fn create(body: DraftBody, reason: Reason) -> Self {
        Self::new(Action::Create, None, Some(body), reason)
    }

    /// `rev` は案を作るときに見ていた版
    pub fn update(no: EntryNo, rev: Rev, body: DraftBody, reason: Reason) -> Self {
        Self::new(Action::Update, Some((no, rev)), Some(body), reason)
    }

    pub fn delete(no: EntryNo, rev: Rev, reason: Reason) -> Self {
        Self::new(Action::Delete, Some((no, rev)), None, reason)
    }

    fn new(action: Action, target: Option<(EntryNo, Rev)>, body: Option<DraftBody>, reason: Reason) -> Self {
        Self { action, target, body, reason, item: None }
    }

    /// 明細の行から作った案にする
    pub(crate) fn of_item(self, item: i64) -> Self {
        Self { item: Some(item), ..self }
    }

    pub fn item(&self) -> Option<i64> {
        self.item
    }
    pub fn action(&self) -> Action {
        self.action
    }
    pub fn target(&self) -> Option<(EntryNo, Rev)> {
        self.target
    }
    pub fn body(&self) -> Option<&DraftBody> {
        self.body.as_ref()
    }
    pub fn reason(&self) -> &str {
        self.reason.as_str()
    }
}

/// 保存する下書きのまとまり。題名と、1件以上の案が要る
pub struct NewDraftSet {
    year: u16,
    title: Title,
    drafts: Vec<NewDraft>,
}

impl NewDraftSet {
    /// `year` は、日付の決まっていない案を、どの年の分とするか
    pub fn new(year: u16, title: Title, drafts: Vec<NewDraft>) -> Result<Self> {
        if drafts.is_empty() { Err(Error::Empty) } else { Ok(Self { year, title, drafts }) }
    }
    pub fn year(&self) -> u16 {
        self.year
    }
    pub fn title(&self) -> &str {
        self.title.as_str()
    }
    pub fn drafts(&self) -> &[NewDraft] {
        &self.drafts
    }
}

/// チャットのAIが作ったり直したりできるのは、そのチャットの年 `only` だけ
pub fn check_year(only: u16, year: u16) -> Result<()> {
    if year == only { Ok(()) } else { Err(Error::OnlyYear(only)) }
}

/// 承認待ちの下書き
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub id: i64,
    pub action: Action,
    /// 直す仕訳の番号と版。追加なら `None`
    pub target: Option<(EntryNo, Rev)>,
    /// 変更後の内容。削除なら `None`
    pub body: Option<DraftBody>,
    pub reason: Reason,
    /// 案のあとに、元の仕訳が変わった
    pub outdated: bool,
    /// 二重かもしれない仕訳の番号。追加の案だけにある。違うと本人が決めれば `None`
    pub twin: Option<EntryNo>,
    /// 事業主貸と事業主借だけの案。個人の口座の、私用の支払いなど
    pub private: bool,
}

impl Draft {
    /// 直す内容。削除の案にはない
    pub fn editable(&self) -> Result<&DraftBody> {
        self.body.as_ref().ok_or(Error::DeleteDraft)
    }

    /// 承認できない理由。承認できるなら `None`
    pub fn problem(&self) -> Option<Error> {
        self.revision().err()
    }

    fn revision(&self) -> Result<Revision> {
        if self.outdated {
            return Err(Error::Conflict);
        }
        if self.private {
            return Err(Error::Private);
        }
        if let Some(no) = self.twin {
            return Err(Error::Twin(no));
        }
        Ok(Revision {
            opening: false,
            target: self.target,
            action: self.action,
            body: self.body.as_ref().map(DraftBody::complete).transpose()?,
            reason: Some(self.reason.clone()),
        })
    }
}

/// まとめて承認する下書きを、帳簿に足す版にする。同じ仕訳への案は1つだけ選べる
pub fn approve_all<'a>(seen: &[&'a Draft]) -> Result<Vec<(&'a Draft, Revision)>> {
    if seen.is_empty() {
        return Err(Error::Empty);
    }
    let mut targets = HashSet::new();
    for (no, _) in seen.iter().filter_map(|d| d.target) {
        if !targets.insert(no) {
            return Err(Error::SameEntry(no));
        }
    }
    seen.iter().map(|d| Ok((*d, d.revision()?))).collect()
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
