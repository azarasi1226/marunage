use super::Happened;
use crate::{AccountId, text::plain};

/// 同じものかを見分ける印。名前と科目が同じなら、同じものとみなす
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RecurringKey {
    /// 数字や記号を除いた名前
    pub name: String,
    /// 科目の番号。小さい順
    pub debits: Vec<AccountId>,
    pub credits: Vec<AccountId>,
}

impl RecurringKey {
    /// 名前に文字がなければ、見分けられないので `None`
    pub fn of(happened: &Happened) -> Option<Self> {
        let sorted = |ids: &[AccountId]| {
            let mut ids = ids.to_vec();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        let key = Self {
            name: plain(&happened.summary),
            debits: sorted(&happened.debits),
            credits: sorted(&happened.credits),
        };
        Some(key).filter(|k| !k.name.is_empty())
    }
}
