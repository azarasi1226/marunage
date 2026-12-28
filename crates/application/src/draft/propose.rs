use super::{NewDraft, parse_draft};
use crate::{Action, Assistant, EntryInput, Error, Result};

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
