use super::{Balance, Books, Section, section};
use crate::{Kind, Part, Place, Standard};

/// 損益計算書。`sales − goods − costs − family − reserve` が利益になる
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profit {
    pub sales: Section,
    /// 売上原価。期末の在庫はマイナス
    pub goods: Section,
    /// 仕入れか在庫があるか。なければ、売上原価は要らない
    pub uses_stock: bool,
    pub costs: Section,
    /// 専従者給与
    pub family: Section,
    /// 貸倒引当金の繰入額 − 繰戻額
    pub reserve: Section,
}

impl Books {
    pub fn profit_statement(&self) -> Profit {
        // 損益計算書のどの部分か
        let part = |b: &Balance| match (b.account.place, b.account.place.part()) {
            (_, Some(Part::Goods)) => 1,
            (Place::Family, _) => 3,
            (Place::ReserveBack | Place::ReserveIn, _) => 4,
            _ if b.account.kind == Kind::Revenue => 0,
            _ => 2,
        };
        let of = |n| {
            let rows = self.balances.iter().filter(move |b| b.account.kind.in_profit() && part(b) == n);
            // 引く側にまとめるので、収益は符号を逆にする
            section(rows.map(move |b| (b, if n > 0 && b.account.kind == Kind::Revenue { -1 } else { 1 })))
        };
        let mut costs = of(2);
        costs.items.sort_by_key(|i| -i.amount);
        let mut goods = of(1);
        // 用紙の順。年初の在庫、仕入れ、年末の在庫
        goods.items.sort_by_key(|i| Place::ALL.iter().position(|p| *p == i.place));
        let held = self.balances.iter().any(|b| b.account.is(Standard::Stock));
        let uses_stock = !goods.items.is_empty() || held || self.stock.is_some();
        Profit { sales: of(0), goods, uses_stock, costs, family: of(3), reserve: of(4) }
    }
}
