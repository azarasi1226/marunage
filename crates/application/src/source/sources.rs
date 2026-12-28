use crate::{Result, SourceKind};

/// これから仕分けるファイル
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceView {
    pub id: i64,
    pub kind: SourceKind,
    pub name: String,
    /// どの口座の明細か。決まっていなければ0
    pub account_id: i64,
    pub count: usize,
    /// 金額の合計
    pub total: i64,
    /// 最初の1件の内容
    pub text: String,
    /// 最初の日と最後の日。`2027-06-13` の形。読めていなければ空
    pub from: String,
    pub to: String,
    pub unread: usize,
    /// 締めた年か、使い始めより前なので除いた行の数
    pub old: usize,
    /// 紙の明細で、残高か合計と合わないところがあるか
    pub doubt: bool,
}

pub trait SourcesQueryService {
    fn sources(&self) -> Result<Vec<SourceView>>;
}

/// これから仕分けるファイル。新しい順。仕分けたものは、承認待ちで見る
pub fn sources(query: &dyn SourcesQueryService) -> Result<Vec<SourceView>> {
    query.sources()
}
