use super::{JournalRow, Profit};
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
    /// 貸倒引当金の繰入額 − 繰戻額
    pub reserve: i64,
    /// 青色申告特別控除を引く前の利益
    pub gain: i64,
    /// 1月から12月までの、売上と仕入れ。売上には、下の2つを含めない
    pub months: [(i64, i64); 12],
    /// 家事消費等
    pub home: i64,
    /// 雑収入
    pub other: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormPart {
    pub total: i64,
    pub rows: Vec<(String, i64)>,
}

impl ProfitForm {
    pub(super) fn new(p: &Profit, gain: i64, places: &[Place], accounts: &[Account], journal: &[JournalRow]) -> Self {
        let part = |name: &str, s: &super::Section| {
            let lines = places.iter().filter(|p| p.section.as_deref() == Some(name)).filter_map(|p| p.name.as_deref());
            let sum = |line| s.items.iter().filter(|i| i.line.as_deref() == Some(line)).map(|i| i.amount).sum();
            let mut rows: Vec<_> = lines.map(|line| (line.to_owned(), sum(line))).collect();
            // 用紙に行のない科目は、空いている行に自分で書くものなので、最後に足す
            rows.extend(s.items.iter().filter(|i| i.line.is_none()).map(|i| (i.name.clone(), i.amount)));
            FormPart { total: s.amount, rows }
        };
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
        Self {
            sales: p.sales.amount,
            goods: part("売上原価", &p.goods),
            costs: part("経費", &p.costs),
            family: p.family.amount,
            reserve: p.reserve.amount,
            gain,
            months,
            home,
            other,
        }
    }
}
