//! 下書き。AIが案を作り、人が承認すると仕訳になる。
use crate::{
    Action, EntryInput, EntryView, Error, NewRevision, Result,
    text::{half_width, parse_amount, parse_date},
};
use domain::{DomainError, DraftBody, DraftLine};

mod approve;
mod edit_draft;
mod pending;
mod propose;
mod reject;
pub use propose::{DraftInput, Proposal};

/// 保存する下書き
pub struct NewDraft {
    pub action: Action,
    /// 直す仕訳の番号と版。追加なら `None`
    pub target: Option<(i64, i64)>,
    /// 削除のときだけ `None`
    pub body: Option<DraftBody>,
    pub reason: String,
}

/// 承認待ちの下書き
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftView {
    pub id: i64,
    pub action: Action,
    /// 変更前の仕訳。追加なら `None`
    pub before: Option<EntryView>,
    /// 変更後の内容。削除なら `None`
    pub after: Option<DraftBody>,
    pub reason: String,
    /// 案のあとに、元の仕訳が変わった
    pub outdated: bool,
}

impl DraftView {
    /// 承認できない理由。承認できるなら `None`
    pub fn problem(&self) -> Option<Error> {
        self.revision().err()
    }

    fn revision(&self) -> Result<NewRevision> {
        if self.outdated {
            return Err(Error::Conflict);
        }
        Ok(NewRevision {
            opening: false,
            target: self.before.as_ref().map(|e| (e.no, e.rev)),
            action: self.action,
            body: self.after.as_ref().map(DraftBody::complete).transpose()?,
            reason: Some(self.reason.clone()),
        })
    }
}

/// 1回の依頼で作られた下書きのまとまり
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftSet {
    pub id: i64,
    pub title: String,
    pub created_by: String,
    pub created_at: String,
    pub drafts: Vec<DraftView>,
}

/// `seen` は画面に出ていた下書き。今の内容と違えば [`Error::Conflict`] にする。
/// どの操作も、全部できるか、何も変えないかのどちらか
pub trait DraftRepository {
    fn add_drafts(&mut self, title: &str, created_by: &str, drafts: &[NewDraft]) -> Result<i64>;
    /// 承認待ちのものだけを、古い案から順に返す
    fn pending(&self) -> Result<Vec<DraftSet>>;
    fn edit_draft(&mut self, seen: &DraftView, body: &DraftBody) -> Result<()>;
    /// 仕訳にして、その番号を返す
    fn approve(&mut self, items: &[(&DraftView, NewRevision)]) -> Result<Vec<i64>>;
    fn reject(&mut self, ids: &[i64]) -> Result<()>;
}

fn parse_draft(year: u16, input: &EntryInput) -> Result<DraftBody> {
    let filled = |s: &str| !half_width(s).is_empty();
    let lines = input
        .lines
        .iter()
        .map(|l| {
            let amount = filled(&l.amount).then(|| parse_amount(&l.amount)).transpose()?;
            Ok(DraftLine { side: l.side, account_id: l.account_id, amount })
        })
        .collect::<std::result::Result<_, DomainError>>()?;
    Ok(DraftBody {
        date: filled(&input.date).then(|| parse_date(&input.date, year)).transpose()?,
        summary: input.summary.trim().to_owned(),
        partner: input.partner.trim().to_owned(),
        lines,
    })
}
