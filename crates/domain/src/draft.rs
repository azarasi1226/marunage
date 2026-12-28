//! 下書き。AIが案を作り、人が承認すると仕訳になる。
use crate::{Action, Amount, Date, Entry, EntryBody, Error, Line, Result, Revision, Side};
use std::collections::HashSet;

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
    pub fn complete(&self) -> Result<EntryBody> {
        let lines = self
            .lines
            .iter()
            .map(|l| {
                let amount = l.amount.ok_or(Error::BadAmount)?;
                Line::new(l.side, l.account_id, amount)
            })
            .collect::<Result<_>>()?;
        EntryBody::new(self.date.ok_or(Error::BadDate)?, &self.summary, &self.partner, lines)
    }
}

/// 保存する下書き
pub struct NewDraft {
    action: Action,
    /// 直す仕訳の番号と版。追加なら `None`
    target: Option<(i64, i64)>,
    /// 削除のときだけ `None`
    body: Option<DraftBody>,
    reason: String,
}

impl NewDraft {
    pub fn create(body: DraftBody, reason: &str) -> Result<Self> {
        Self::new(Action::Create, None, Some(body), reason)
    }

    /// `rev` は案を作るときに見ていた版
    pub fn update(no: i64, rev: i64, body: DraftBody, reason: &str) -> Result<Self> {
        Self::new(Action::Update, Some((no, rev)), Some(body), reason)
    }

    pub fn delete(no: i64, rev: i64, reason: &str) -> Result<Self> {
        Self::new(Action::Delete, Some((no, rev)), None, reason)
    }

    fn new(action: Action, target: Option<(i64, i64)>, body: Option<DraftBody>, reason: &str) -> Result<Self> {
        let reason = reason.trim();
        if reason.is_empty() {
            Err(Error::EmptyReason)
        } else {
            Ok(Self { action, target, body, reason: reason.into() })
        }
    }

    pub fn action(&self) -> Action {
        self.action
    }
    pub fn target(&self) -> Option<(i64, i64)> {
        self.target
    }
    pub fn body(&self) -> Option<&DraftBody> {
        self.body.as_ref()
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

/// 保存する下書きのまとまり。題名と、1件以上の案が要る
pub struct NewDraftSet {
    title: String,
    drafts: Vec<NewDraft>,
}

impl NewDraftSet {
    pub fn new(title: &str, drafts: Vec<NewDraft>) -> Result<Self> {
        let title = title.trim();
        if title.is_empty() {
            return Err(Error::EmptyTitle);
        }
        if drafts.is_empty() { Err(Error::Empty) } else { Ok(Self { title: title.into(), drafts }) }
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn drafts(&self) -> &[NewDraft] {
        &self.drafts
    }
}

/// 承認待ちの下書き
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub id: i64,
    pub action: Action,
    /// 変更前の仕訳。追加なら `None`
    pub before: Option<Entry>,
    /// 変更後の内容。削除なら `None`
    pub after: Option<DraftBody>,
    pub reason: String,
    /// 案のあとに、元の仕訳が変わった
    pub outdated: bool,
}

impl Draft {
    /// 承認できない理由。承認できるなら `None`
    pub fn problem(&self) -> Option<Error> {
        self.revision().err()
    }

    fn revision(&self) -> Result<Revision> {
        if self.outdated {
            return Err(Error::Conflict);
        }
        Ok(Revision {
            opening: false,
            target: self.before.as_ref().map(|e| (e.no, e.rev)),
            action: self.action,
            body: self.after.as_ref().map(DraftBody::complete).transpose()?,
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
    for e in seen.iter().filter_map(|d| d.before.as_ref()) {
        if !targets.insert(e.no) {
            return Err(Error::SameEntry(e.no));
        }
    }
    seen.iter().map(|d| Ok((*d, d.revision()?))).collect()
}

/// 1回の依頼で作られた下書きのまとまり
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftSet {
    pub id: i64,
    pub title: String,
    pub created_by: String,
    pub created_at: String,
    pub drafts: Vec<Draft>,
}

/// `seen` は画面に出ていた下書き。今の内容と違えば [`Error::Conflict`] にする。
/// どの操作も、全部できるか、何も変えないかのどちらか
pub trait DraftRepository {
    fn add_drafts(&mut self, created_by: &str, set: &NewDraftSet) -> Result<i64>;
    /// 承認待ちのものだけを、古い案から順に返す
    fn pending(&self) -> Result<Vec<DraftSet>>;
    fn edit_draft(&mut self, seen: &Draft, body: &DraftBody) -> Result<()>;
    /// 仕訳にして、その番号を返す
    fn approve(&mut self, items: &[(&Draft, Revision)]) -> Result<Vec<i64>>;
    fn reject(&mut self, ids: &[i64]) -> Result<()>;
}
