use crate::{Amount, Date};

/// 紙から読んだ、領収書の1枚
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub date: Option<Date>,
    pub total: Option<Amount>,
    /// 店の名前と、買ったもの
    pub text: String,
}
