use super::{Draft, DraftBody, NewDraftSet};
use crate::{Recorded, Result, Revision, Title};

/// `seen` は画面に出ていた下書き。今の内容と違えば [`crate::Error::Conflict`] にする。
/// どの操作も、全部できるか、何も変えないかのどちらか
pub trait DraftRepository {
    /// 明細から作った案なら、その明細を仕分け済みにする。
    /// 締めた年の案があれば [`crate::Error::Closed`]
    fn add_drafts(&mut self, created_by: &str, set: &NewDraftSet) -> Result<i64>;
    fn rename_drafts(&mut self, set: i64, title: &Title) -> Result<()>;
    fn edit_drafts(&mut self, items: &[(&Draft, DraftBody)]) -> Result<()>;
    /// 登録済みの仕訳とは、別の支払いだと決める
    fn settle(&mut self, items: &[&Draft]) -> Result<()>;
    /// 同じ領収書に見えても、全部入れると決める
    fn keep_copies(&mut self, seen: &Draft) -> Result<()>;
    /// 仕訳にする。同じ仕訳への、ほかの承認待ちの下書きは却下する
    fn approve(&mut self, items: &[(&Draft, Revision)]) -> Result<Vec<Recorded>>;
    fn reject(&mut self, ids: &[i64]) -> Result<()>;
    /// 却下したものを、承認待ちに戻す。元の仕訳が変わっていたり、同じ明細からほかの下書きができていたりすれば
    /// [`crate::Error::Conflict`]、締めた年の分なら [`crate::Error::Closed`]
    fn undo_reject(&mut self, ids: &[i64]) -> Result<()>;
}
