use super::{Draft, DraftBody, DraftSet, NewDraftSet};
use crate::{Result, Revision};

/// `seen` は画面に出ていた下書き。今の内容と違えば [`crate::Error::Conflict`] にする。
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
