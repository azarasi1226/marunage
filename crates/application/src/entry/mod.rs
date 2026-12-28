//! 仕訳。
use crate::{
    Error, Ledger, Result, Side,
    text::{parse_amount, parse_date},
};
use domain::{DomainError, EntryBody, Line};

mod entries;
mod find_entries;
mod history;
mod register;
mod remove;
mod restore;
mod revise;
pub use find_entries::Filter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineInput {
    pub side: Side,
    /// まだ選んでいなければ0
    pub account_id: i64,
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInput {
    pub date: String,
    pub summary: String,
    pub partner: String,
    pub lines: Vec<LineInput>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineView {
    pub side: Side,
    pub account_id: i64,
    pub account_name: String,
    pub amount: i64,
}

/// 仕訳の1つの版
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryView {
    pub no: i64,
    pub rev: i64,
    pub action: Action,
    pub date: String,
    pub summary: String,
    pub partner: String,
    pub recorded_at: String,
    pub lines: Vec<LineView>,
}

impl EntryView {
    /// 「水道光熱費 / 普通預金」の形
    pub fn accounts_label(&self) -> String {
        let names = |side| {
            let v: Vec<_> = self.lines.iter().filter(|l| l.side == side).map(|l| l.account_name.as_str()).collect();
            v.join("、")
        };
        if self.lines.is_empty() {
            return String::new();
        }
        format!("{} / {}", names(Side::Debit), names(Side::Credit))
    }
    pub fn total(&self) -> i64 {
        self.lines.iter().filter(|l| l.side == Side::Debit).map(|l| l.amount).sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Create,
    Update,
    Delete,
    Restore,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Create => "作成",
            Self::Update => "変更",
            Self::Delete => "削除",
            Self::Restore => "復元",
        }
    }
}

/// 帳簿に足す1つの版
pub struct NewRevision {
    /// 使い始めの残高か。ふつうの仕訳とは互いに直せない
    pub opening: bool,
    /// 直す仕訳の番号と、見ていた版。新しい仕訳なら `None`
    pub target: Option<(i64, i64)>,
    pub action: Action,
    /// 削除のときだけ `None`
    pub body: Option<EntryBody>,
    pub reason: Option<String>,
}

pub trait EntryRepository {
    /// 見ていた版が最新でなければ [`Error::Conflict`]
    fn append(&mut self, revision: NewRevision) -> Result<i64>;
    /// 使い始めの残高は含めない。科目の名前は、今の名前で返す
    fn current(&self, year: u16) -> Result<Vec<EntryView>>;
    /// 古い版から順に返す
    fn history(&self, no: i64) -> Result<Vec<EntryView>>;
}

impl Ledger {
    fn change(&mut self, no: i64, rev: i64, action: Action, body: Option<EntryBody>, reason: &str) -> Result<()> {
        let reason = Some(reason.trim()).filter(|r| !r.is_empty()).map(str::to_owned);
        self.repo.append(NewRevision { opening: false, target: Some((no, rev)), action, body, reason }).map(|_| ())
    }
}

fn parse(year: u16, input: &EntryInput) -> Result<EntryBody> {
    if input.lines.iter().any(|l| l.account_id == 0) {
        return Err(Error::NoAccount);
    }
    let lines = input
        .lines
        .iter()
        .map(|l| Ok(Line { side: l.side, account_id: l.account_id, amount: parse_amount(&l.amount)? }))
        .collect::<std::result::Result<Vec<_>, DomainError>>()?;
    Ok(EntryBody::new(parse_date(&input.date, year)?, &input.summary, &input.partner, lines)?)
}
