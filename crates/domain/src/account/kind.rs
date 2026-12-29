#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Asset,
    Liability,
    Equity,
    Revenue,
    Expense,
}

impl Kind {
    /// 損益計算書に載るか
    pub fn in_profit(self) -> bool {
        matches!(self, Self::Revenue | Self::Expense)
    }
    /// 帳票に出すときの符号。どの分類も、ふつうに増えたときにプラスになる
    pub fn sign(self) -> i64 {
        if matches!(self, Self::Asset | Self::Expense) { 1 } else { -1 }
    }
}

/// 計算で使う特別な科目
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// 事業主貸
    OwnerDraw,
    /// 事業主借
    OwnerLoan,
    /// 元入金
    Capital,
    /// 商品。年末に、数えた在庫の金額になる
    Stock,
    /// 期首商品棚卸高
    OpeningStock,
    /// 期末商品棚卸高
    ClosingStock,
}

impl Role {
    /// 事業主貸か事業主借か。事業のお金ではない出入りに使う
    pub fn is_owner(self) -> bool {
        matches!(self, Self::OwnerDraw | Self::OwnerLoan)
    }
}
