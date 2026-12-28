use super::read_draft;
use crate::{Assistant, EntryInput, Result};
use domain::{NewDraft, NewDraftSet};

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

impl Assistant {
    /// 分からない日付や金額は空欄のまま出せる。1件でも読めないものがあれば、全部を断る
    pub fn propose(&mut self, year: u16, title: &str, inputs: &[DraftInput]) -> Result<i64> {
        let draft = |i: &DraftInput| match &i.proposal {
            Proposal::Create(e) => NewDraft::create(read_draft(year, e)?, &i.reason),
            Proposal::Update { no, rev, after } => NewDraft::update(*no, *rev, read_draft(year, after)?, &i.reason),
            Proposal::Delete { no, rev } => NewDraft::delete(*no, *rev, &i.reason),
        };
        let drafts = inputs.iter().map(draft).collect::<Result<_>>()?;
        self.store.add_drafts(&self.name, &NewDraftSet::new(title, drafts)?)
    }
}
