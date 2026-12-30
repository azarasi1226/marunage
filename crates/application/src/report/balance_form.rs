use super::{BalanceSheet, FormPart, FormRow};
use crate::Part;

/// 用紙の形にした貸借対照表。資本の部の最後に、今年の利益を足す
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceForm {
    pub assets: FormPart,
    pub debts: FormPart,
    pub capital: FormPart,
}

impl BalanceForm {
    pub(super) fn new(b: &BalanceSheet, gain: i64) -> Self {
        let mut capital = FormPart::new(Part::Capital, &b.capital);
        capital.amount += gain;
        capital
            .rows
            .push(FormRow { name: "青色申告特別控除前の所得金額".into(), opening: 0, amount: gain });
        Self { assets: FormPart::new(Part::Assets, &b.assets), debts: FormPart::new(Part::Debts, &b.debts), capital }
    }
}
