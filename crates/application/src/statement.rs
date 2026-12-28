//! 決算書の部分ごとのまとめ。
use crate::{Balance, Books, Kind, Place};

/// まとめの1行。1つの科目に当たる
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub account_id: i64,
    pub name: String,
    /// 用紙での行の名前。科目の名前のまま載せるなら `None`
    pub line: Option<String>,
    pub opening: i64,
    pub amount: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub items: Vec<Item>,
    pub opening: i64,
    pub amount: i64,
}

/// 損益計算書。`sales − goods − costs − family − reserve` が利益になる
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profit {
    pub sales: Section,
    /// 売上原価。期末の在庫はマイナス
    pub goods: Section,
    pub costs: Section,
    /// 専従者給与
    pub family: Section,
    /// 貸倒引当金の繰入額 − 繰戻額
    pub reserve: Section,
}

/// 貸借対照表。資本に利益は含めない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceSheet {
    pub assets: Section,
    pub debts: Section,
    pub capital: Section,
}

fn section<'a>(places: &[Place], rows: impl Iterator<Item = (&'a Balance, i64)>) -> Section {
    let mut s = Section::default();
    for (b, sign) in rows {
        let line = places.iter().find(|p| p.id == b.account.place).and_then(|p| p.name.clone());
        let (opening, amount) = (sign * b.opening, sign * b.amount);
        s.opening += opening;
        s.amount += amount;
        s.items.push(Item { account_id: b.account.id, name: b.account.name.clone(), line, opening, amount });
    }
    s
}

impl Books {
    pub fn profit_statement(&self, places: &[Place]) -> Profit {
        // 損益計算書のどの部分か
        let part = |b: &Balance| {
            let place = places.iter().find(|p| p.id == b.account.place);
            match place.map(|p| (p.section.as_deref(), p.name.as_deref())) {
                Some((Some("売上原価"), _)) => 1,
                Some((_, Some("専従者給与"))) => 3,
                Some((_, Some("貸倒引当金の繰戻額" | "貸倒引当金の繰入額"))) => 4,
                _ if b.account.kind == Kind::Revenue => 0,
                _ => 2,
            }
        };
        let of = |n| {
            let rows = self.balances.iter().filter(move |b| b.account.kind.in_profit() && part(b) == n);
            // 引く側にまとめるので、収益は符号を逆にする
            section(places, rows.map(move |b| (b, if n > 0 && b.account.kind == Kind::Revenue { -1 } else { 1 })))
        };
        let mut costs = of(2);
        costs.items.sort_by_key(|i| -i.amount);
        Profit { sales: of(0), goods: of(1), costs, family: of(3), reserve: of(4) }
    }

    pub fn balance_sheet(&self, places: &[Place]) -> BalanceSheet {
        let of = |kind| section(places, self.balances.iter().filter(|b| b.account.kind == kind).map(|b| (b, 1)));
        BalanceSheet { assets: of(Kind::Asset), debts: of(Kind::Liability), capital: of(Kind::Equity) }
    }
}
