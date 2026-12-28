use super::{BalanceSheet, FormPart, FormRow};
use crate::Place;

/// 用紙の形にした貸借対照表。資本の部の最後に、今年の利益を足す
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceForm {
    pub assets: FormPart,
    pub debts: FormPart,
    pub capital: FormPart,
}

impl BalanceForm {
    pub(super) fn new(b: &BalanceSheet, gain: i64, places: &[Place]) -> Self {
        let mut capital = FormPart::new("資本の部", &b.capital, places);
        capital.amount += gain;
        capital
            .rows
            .push(FormRow { name: "青色申告特別控除前の所得金額".into(), opening: 0, amount: gain });
        let part = |name, section| FormPart::new(name, section, places);
        Self { assets: part("資産の部", &b.assets), debts: part("負債の部", &b.debts), capital }
    }
}
