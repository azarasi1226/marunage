use super::SourceItem;

/// 同じ相手への、同じ向きの明細。科目はこのまとまりごとに決める
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceGroup<'a> {
    pub key: String,
    pub items: Vec<&'a SourceItem>,
}
