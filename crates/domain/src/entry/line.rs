use crate::{Amount, Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Debit,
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
    account_id: i64,
    amount: Amount,
}

impl Line {
    /// 科目を選んでいなければ `account_id` は0
    pub fn new(side: Side, account_id: i64, amount: Amount) -> Result<Self> {
        if account_id == 0 { Err(Error::NoAccount) } else { Ok(Self { side, account_id, amount }) }
    }
    pub fn side(&self) -> Side {
        self.side
    }
    pub fn account_id(&self) -> i64 {
        self.account_id
    }
    pub fn amount(&self) -> Amount {
        self.amount
    }
}
