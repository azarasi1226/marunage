use crate::{AccountId, Amount};

/// 仕訳の左右
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// 借方。左側
    Debit,
    /// 貸方。右側
    Credit,
}

impl Side {
    /// 残高を「借方 − 貸方」で数えるときの符号
    pub fn sign(self) -> i64 {
        if self == Self::Debit { 1 } else { -1 }
    }
}

/// 仕訳の1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    side: Side,
    account_id: AccountId,
    amount: Amount,
}

impl Line {
    pub fn new(side: Side, account_id: AccountId, amount: Amount) -> Self {
        Self { side, account_id, amount }
    }
    pub fn side(&self) -> Side {
        self.side
    }
    pub fn account_id(&self) -> AccountId {
        self.account_id
    }
    pub fn amount(&self) -> Amount {
        self.amount
    }
}
