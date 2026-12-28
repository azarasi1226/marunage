use super::{FormPart, JournalRow, Profit};
use crate::{Account, Place, Side};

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
    pub(super) fn new(p: &Profit, gain: i64, places: &[Place], accounts: &[Account], journal: &[JournalRow]) -> Self {
        let mut goods = FormPart::new("売上原価", &p.goods, places);
        // 引く金額だが、用紙にはそのままの金額を書く
        if let Some(last) = goods.rows.iter_mut().find(|r| r.name == "期末商品棚卸高") {
            last.amount = -last.amount;
        }
        let line = |id| {
            let account = accounts.iter().find(|a| a.id == id)?;
            Some((account, places.iter().find(|p| p.id == account.place)?.name.as_deref()?))
        };
        let (mut months, mut home, mut other) = ([(0, 0); 12], 0, 0);
        for r in journal {
            let month = r.date.get(5..7).and_then(|m| m.parse::<usize>().ok()).unwrap_or(0);
            for l in &r.lines {
                let Some((account, line)) = line(l.account_id) else { continue };
                let amount = account.kind.sign() * if l.side == Side::Debit { l.amount } else { -l.amount };
                match (line, account.name.as_str()) {
                    ("売上(収入)金額", "家事消費等") => home += amount,
                    ("売上(収入)金額", "雑収入") => other += amount,
                    ("売上(収入)金額", _) => months[month - 1].0 += amount,
                    ("仕入金額", _) => months[month - 1].1 += amount,
                    _ => {}
                }
            }
        }
        let reserve = |line| -> i64 {
            p.reserve.items.iter().filter(|i| i.line.as_deref() == Some(line)).map(|i| i.amount).sum()
        };
        Self {
            sales: p.sales.amount,
            goods,
            costs: FormPart::new("経費", &p.costs, places),
            family: p.family.amount,
            reserve: (-reserve("貸倒引当金の繰戻額"), reserve("貸倒引当金の繰入額")),
            gain,
            months,
            home,
            other,
        }
    }
}
