use crate::{AccountId, Date};

/// 帳簿にあった1件。決まって来るものを探す材料
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Happened {
    pub date: Date,
    pub summary: String,
    pub partner: String,
    pub debits: Vec<AccountId>,
    pub credits: Vec<AccountId>,
    pub amount: i64,
}
