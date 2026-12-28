use crate::{Draft, EntryView};

/// 画面に出す、承認待ちの下書き
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftView {
    pub draft: Draft,
    /// 変更前の仕訳。追加なら `None`
    pub before: Option<EntryView>,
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
