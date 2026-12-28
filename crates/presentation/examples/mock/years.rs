//! 年ごとの見本。2027年は1年分、2028年は始まって3月までの分
use super::{Data, Entry, Figure, Holding, Leg, Part, Rule, parse, yen};
use slint::{Model, ModelRc, SharedString, VecModel};

pub type Row = (i32, &'static str, &'static str, &'static str, &'static str, i64, &'static str);

pub const ENTRIES: [Row; 14] = [
    (14, "3/20", "携帯電話 3月分", "", "通信費 / 未払金", 4980, "AI"),
    (13, "3/13", "電気代 3月分", "", "水道光熱費 / 普通預金", 6200, "AI"),
    (12, "3/10", "カード引き落とし", "", "未払金 / 普通預金", 4980, "AI"),
    (11, "2/29", "専従者給与 2月分", "", "専従者給与 / 普通預金", 50_000, "本人"),
    (10, "2/27", "家賃 2月分", "みどり不動産", "地代家賃 / 普通預金", 80_000, "AI"),
    (9, "2/25", "売上 1月分", "あおば商事", "普通預金 359160 + 事業主貸 40840 / 売上", 400_000, "本人"),
    (8, "2/20", "携帯電話 2月分", "", "通信費 / 未払金", 4980, "AI"),
    (7, "2/13", "電気代 2月分", "", "水道光熱費 / 普通預金", 6900, "AI"),
    (6, "2/10", "カード引き落とし", "", "未払金 / 普通預金", 18_000, "AI"),
    (5, "1/31", "専従者給与 1月分", "", "専従者給与 / 普通預金", 50_000, "本人"),
    (4, "1/27", "家賃 1月分", "みどり不動産", "地代家賃 / 普通預金", 80_000, "AI"),
    (3, "1/25", "売上 12月分", "あおば商事", "普通預金 359160 + 事業主貸 40840 / 売上", 400_000, "本人"),
    (2, "1/20", "携帯電話 1月分", "", "通信費 / 未払金", 4980, "AI"),
    (1, "1/13", "電気代 1月分", "", "水道光熱費 / 普通預金", 6400, "AI"),
];

/// 2027年の貸借対照表から、事業主貸を除いて移した残高
pub const OPENING: &str = "普通預金 708000 + 商品 80000 + 車両運搬具 200000 / 未払金 18000 + 元入金 970000";

pub fn rules() -> ModelRc<Rule> {
    let rule = |name: &str, accounts: &str, amount: &str, done: usize| Rule {
        name: name.into(),
        accounts: accounts.into(),
        amount: amount.into(),
        steady: name != "電気代",
        dates: ModelRc::new(VecModel::from_iter((1..=12).map(|m| format!("{m}/28").into()))),
        months: ModelRc::new(VecModel::from_iter((0..12).map(|m| if m < done { 1 } else { 4 }))),
    };
    ModelRc::new(VecModel::from(vec![
        rule("家賃", "地代家賃 / 普通預金", "80,000", 2),
        rule("電気代", "水道光熱費 / 普通預金", "6,400", 3),
        rule("携帯電話", "通信費 / 未払金", "4,980", 3),
    ]))
}

/// 決算書に出す金額
#[derive(Clone)]
pub struct Books {
    sales: Figure,
    cost: Figure,
    costs: ModelRc<Figure>,
    goods: Figure,
    goods_parts: ModelRc<Figure>,
    family: Figure,
    gain: Figure,
    assets: Part,
    debts: Part,
    capital: Part,
}

fn show(n: i64) -> SharedString {
    if n == 0 { SharedString::new() } else { yen(n).into() }
}

fn figure(name: &str, amount: i64) -> Figure {
    Figure { name: name.into(), amount: yen(amount).into(), value: amount as f32, ..Default::default() }
}

impl Books {
    /// いま画面に入っている金額
    pub fn read(data: &Data) -> Self {
        Self {
            sales: data.get_sales(),
            cost: data.get_cost(),
            costs: data.get_costs(),
            goods: data.get_goods(),
            goods_parts: data.get_goods_parts(),
            family: data.get_family(),
            gain: data.get_gain(),
            assets: data.get_assets(),
            debts: data.get_debts(),
            capital: data.get_capital(),
        }
    }

    pub fn show(&self, data: &Data) {
        let b = self.clone();
        data.set_sales(b.sales);
        data.set_cost(b.cost);
        data.set_costs(b.costs);
        data.set_uses_stock(b.goods.value > 0.0);
        data.set_goods(b.goods);
        data.set_goods_parts(b.goods_parts);
        data.set_family(b.family);
        data.set_gain(b.gain);
        data.set_assets(b.assets);
        data.set_debts(b.debts);
        data.set_capital(b.capital);
    }

    /// 仕訳を足し合わせて作る
    pub fn sum(data: &Data, opening: &Entry, entries: &[Entry]) -> Self {
        let accounts: Vec<_> = data.get_accounts().iter().collect();
        // 借方の合計から貸方の合計を引いた額
        let net = |e: &Entry, id: usize| {
            let side = |legs: &ModelRc<Leg>| -> i64 {
                legs.iter().filter(|l| l.account == id as i32).filter_map(|l| parse(&l.amount)).sum()
            };
            side(&e.debits) - side(&e.credits)
        };
        // 分類ごとの (名前, 年初, いま)
        let of = |kind: i32| -> Vec<(SharedString, i64, i64)> {
            let sign = if kind == 1 || kind == 2 { 1 } else { -1 };
            let row = |(id, a): (usize, &super::Account)| {
                let start = sign * net(opening, id);
                (a.name.clone(), start, start + sign * entries.iter().map(|e| net(e, id)).sum::<i64>())
            };
            let used = accounts.iter().enumerate().filter(|(_, a)| a.kind == kind).map(row);
            used.filter(|r| r.1 != 0 || r.2 != 0).collect()
        };
        let total = |rows: &[(SharedString, i64, i64)]| rows.iter().map(|r| r.2).sum::<i64>();
        let sales = total(&of(0));
        let (family, mut costs): (Vec<_>, Vec<_>) = of(1).into_iter().partition(|r| r.0 == "専従者給与");
        costs.sort_by_key(|r| -r.2);
        let gain = sales - total(&costs) - total(&family);
        let part = |name: &str, rows: Vec<(SharedString, i64, i64)>, gain: Option<i64>| {
            let mut list: Vec<_> = rows
                .iter()
                .map(|r| Holding { name: r.0.clone(), opening: show(r.1), amount: show(r.2), ..Default::default() })
                .collect();
            list.extend(gain.map(|n| Holding {
                name: "今年の利益".into(),
                formal: "青色申告特別控除前の所得金額".into(),
                amount: show(n),
                ..Default::default()
            }));
            Part {
                name: name.into(),
                opening: yen(rows.iter().map(|r| r.1).sum()).into(),
                amount: yen(total(&rows) + gain.unwrap_or(0)).into(),
                rows: ModelRc::new(VecModel::from(list)),
            }
        };
        Self {
            sales: figure("売上", sales),
            cost: figure("経費", total(&costs)),
            costs: ModelRc::new(VecModel::from_iter(costs.iter().map(|r| figure(&r.0, r.2)))),
            goods: Figure::default(),
            goods_parts: ModelRc::default(),
            family: if family.is_empty() { Figure::default() } else { figure("専従者給与", total(&family)) },
            gain: figure("利益", gain),
            assets: part("資産の部", of(2), None),
            debts: part("負債の部", of(3), None),
            capital: part("資本の部", of(4), Some(gain)),
        }
    }

    /// 科目の名前と金額
    pub fn amounts(&self) -> Vec<(SharedString, SharedString)> {
        let figures = self.costs.iter().chain(self.goods_parts.iter()).chain([self.family.clone(), self.sales.clone()]);
        let parts = [&self.assets, &self.debts, &self.capital];
        let held = parts.into_iter().flat_map(|p| p.rows.iter().collect::<Vec<_>>());
        figures.map(|f| (f.name, f.amount)).chain(held.map(|h| (h.name, h.amount))).collect()
    }
}
