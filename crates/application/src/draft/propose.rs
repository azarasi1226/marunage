use super::read_ai_draft;
use crate::{AccountRepository, DraftRepository, EntryInput, EntryNo, EntryRepository, Result, Rev};
use domain::{NewDraft, NewDraftSet, Reason, Title, check_year};

/// 帳簿への提案。`rev` は案を作るときに見ていた版
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proposal {
    /// 仕訳を足す
    Create(EntryInput),
    /// 仕訳を直す。`after` は直したあとの内容の全部
    Update { no: EntryNo, rev: Rev, after: EntryInput },
    /// 仕訳を消す
    Delete { no: EntryNo, rev: Rev },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftInput {
    pub proposal: Proposal,
    pub reason: String,
}

/// 分からない日付や金額、何に使ったかは、空欄のまま出せる。何で払ったかが空なら断る。1件でも読めないものがあれば、全部を断る。
/// 日付のない案は `year` の分とする。締めた年の案は出せない。
/// `only` があれば、その年の案だけを出せる
pub fn propose(
    store: &mut (impl DraftRepository + EntryRepository + AccountRepository + ?Sized),
    created_by: &str,
    only: Option<u16>,
    year: u16,
    title: &str,
    inputs: &[DraftInput],
) -> Result<i64> {
    let accounts = store.accounts()?;
    let read = |input: &EntryInput| read_ai_draft(&accounts, year, input);
    let draft = |i: &DraftInput| {
        let reason = Reason::new(&i.reason)?;
        Ok(match &i.proposal {
            Proposal::Create(e) => NewDraft::create(read(e)?, reason),
            Proposal::Update { no, rev, after } => NewDraft::update(*no, *rev, read(after)?, reason),
            Proposal::Delete { no, rev } => NewDraft::delete(*no, *rev, reason),
        })
    };
    let list = inputs.iter().map(draft).collect::<Result<Vec<_>>>()?;
    if let Some(only) = only {
        check_year(only, year)?;
        for draft in &list {
            let old = draft.target().map(|(no, _)| store.find_entry(no)).transpose()?.flatten();
            let dates = [draft.body().and_then(|b| b.date), old.map(|e| e.body.date())];
            dates.into_iter().flatten().try_for_each(|date| check_year(only, date.year()))?;
        }
    }
    store.add_drafts(created_by, &NewDraftSet::new(year, Title::new(title)?, list)?)
}
