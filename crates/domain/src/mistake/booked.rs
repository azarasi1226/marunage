use crate::{EntryNo, Happened, Rev};

/// 帳簿にある1件。ミスを探す材料
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booked {
    pub no: EntryNo,
    /// 最新の版
    pub rev: Rev,
    pub item: Happened,
    /// 下書きから作ったなら、そのまとまり
    pub set: Option<i64>,
    /// 承認する前に、これとは別の支払いだとユーザーが決めた仕訳
    pub apart: Vec<EntryNo>,
}
