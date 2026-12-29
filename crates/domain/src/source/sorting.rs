use crate::{AccountId, Partner, Reason, Summary};

/// まとまりに付ける科目と摘要と取引先
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sorting {
    /// 分からなければ `None`
    pub account_id: Option<AccountId>,
    pub summary: Option<Summary>,
    pub partner: Option<Partner>,
    pub reason: Reason,
}
