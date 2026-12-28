use super::{Books, Section, section};
use crate::{Kind, Place};

/// 貸借対照表。資本に利益は含めない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceSheet {
    pub assets: Section,
    pub debts: Section,
    pub capital: Section,
}

impl Books {
    pub fn balance_sheet(&self, places: &[Place]) -> BalanceSheet {
        let of = |kind| section(places, self.balances.iter().filter(|b| b.account.kind == kind).map(|b| (b, 1)));
        BalanceSheet { assets: of(Kind::Asset), debts: of(Kind::Liability), capital: of(Kind::Equity) }
    }
}
