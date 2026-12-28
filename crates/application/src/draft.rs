//! 下書き。AIが案を作り、人が承認すると仕訳になる。
use crate::{
    Account, Action, EntryInput, EntryView, Error, Ledger, NewRevision, Repository, Result, half_width, parse_amount,
    parse_date,
};
use domain::{DomainError, DraftBody, DraftLine};
use std::collections::HashSet;

/// 帳簿への提案。`rev` は案を作るときに見ていた版
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proposal {
    Create(EntryInput),
    Update { no: i64, rev: i64, after: EntryInput },
    Delete { no: i64, rev: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftInput {
    pub proposal: Proposal,
    pub reason: String,
}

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

/// AIが使う機能の入り口。読むことと案を出すことだけができ、帳簿は変えられない
pub struct Assistant {
    repo: Box<dyn Repository>,
    name: String,
}

impl Assistant {
    /// `name` は、案を作ったAIの名前として残る
    pub fn new(repo: Box<dyn Repository>, name: &str) -> Self {
        Self { repo, name: name.to_owned() }
    }
    pub fn accounts(&self) -> Result<Vec<Account>> {
        Ok(self.repo.accounts()?.into_iter().filter(|a| a.shown).collect())
    }
    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        self.repo.current(year)
    }
    pub fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        self.repo.history(no)
    }
    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        self.repo.pending()
    }
    /// 分からない日付や金額は空欄のまま出せる。1件でも読めないものがあれば、全部を断る
    pub fn propose(&mut self, year: u16, title: &str, inputs: &[DraftInput]) -> Result<i64> {
        let title = title.trim();
        if title.is_empty() {
            return Err(Error::EmptyTitle);
        }
        if inputs.is_empty() {
            return Err(Error::Empty);
        }
        let drafts = inputs.iter().map(|i| new_draft(year, i)).collect::<Result<Vec<_>>>()?;
        self.repo.add_drafts(title, &self.name, &drafts)
    }
}

impl Ledger {
    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        self.repo.pending()
    }
    /// 承認する前に内容を直す
    pub fn edit_draft(&mut self, seen: &DraftView, year: u16, input: &EntryInput) -> Result<()> {
        self.repo.edit_draft(seen, &parse_draft(year, input)?)
    }
    /// 画面に出ていた内容のまま仕訳にする。1件でもできなければ、全部を取り消す
    pub fn approve(&mut self, seen: &[&DraftView]) -> Result<Vec<i64>> {
        if seen.is_empty() {
            return Err(Error::Empty);
        }
        let mut targets = HashSet::new();
        for e in seen.iter().filter_map(|d| d.before.as_ref()) {
            if !targets.insert(e.no) {
                return Err(Error::SameEntry(e.no));
            }
        }
        let items = seen.iter().map(|d| Ok((*d, d.revision()?))).collect::<Result<Vec<_>>>()?;
        self.repo.approve(&items)
    }
    pub fn reject(&mut self, ids: &[i64]) -> Result<()> {
        if ids.is_empty() {
            return Err(Error::Empty);
        }
        self.repo.reject(ids)
    }
}

fn new_draft(year: u16, input: &DraftInput) -> Result<NewDraft> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(Error::EmptyReason);
    }
    let (action, target, body) = match &input.proposal {
        Proposal::Create(e) => (Action::Create, None, Some(parse_draft(year, e)?)),
        Proposal::Update { no, rev, after } => (Action::Update, Some((*no, *rev)), Some(parse_draft(year, after)?)),
        Proposal::Delete { no, rev } => (Action::Delete, Some((*no, *rev)), None),
    };
    Ok(NewDraft { action, target, body, reason: reason.to_owned() })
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
