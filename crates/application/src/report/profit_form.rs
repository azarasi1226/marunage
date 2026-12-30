use super::{FormPart, JournalRow, Profit};
use crate::{Account, Part, Place, Standard, month_of};

/// 用紙の形にした損益計算書。使っていない行も載せる
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfitForm {
    /// 雑収入なども含めた、売上(収入)金額
    pub sales: i64,
    pub goods: FormPart,
    pub costs: FormPart,
    /// 専従者給与
    pub family: i64,
    /// 貸倒引当金の、繰戻額と繰入額
    pub reserve: (i64, i64),
    /// 青色申告特別控除を引く前の利益
    pub gain: i64,
    /// 1月から12月までの、売上と仕入れ。売上には、下の2つを含めない
    pub months: [(i64, i64); 12],
    /// 家事消費等
    pub home: i64,
    /// 雑収入
    pub other: i64,
}

impl ProfitForm {
    pub(super) fn new(p: &Profit, gain: i64, accounts: &[Account], journal: &[JournalRow]) -> Self {
        let mut goods = p.goods.clone();
        // 引く金額だが、用紙にはそのままの金額を書く
        for last in goods.items.iter_mut().filter(|i| i.place == Place::ClosingStock) {
            last.amount = -last.amount;
        }
        let (mut months, mut home, mut other) = ([(0, 0); 12], 0, 0);
        for r in journal {
            let Some(month) = month_of(&r.date).map(usize::from) else { continue };
            for l in &r.lines {
                let Some(account) = l.account_id.and_then(|id| accounts.iter().find(|a| a.id == id)) else { continue };
                let amount = account.kind.sign() * l.side.sign() * l.amount;
                match (account.place, account.standard) {
                    (Place::Sales, Some(Standard::HomeUse)) => home += amount,
                    (Place::Sales, Some(Standard::SideIncome)) => other += amount,
                    (Place::Sales, _) => months[month - 1].0 += amount,
                    (Place::Purchases, _) => months[month - 1].1 += amount,
                    _ => {}
                }
            }
        }
        let reserve = |place| -> i64 { p.reserve.items.iter().filter(|i| i.place == place).map(|i| i.amount).sum() };
        Self {
            sales: p.sales.amount,
            goods: FormPart::new(Part::Goods, &goods),
            costs: FormPart::new(Part::Costs, &p.costs),
            family: p.family.amount,
            reserve: (-reserve(Place::ReserveBack), reserve(Place::ReserveIn)),
            gain,
            months,
            home,
            other,
        }
    }
}
