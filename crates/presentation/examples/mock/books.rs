//! 決算書の見本
use super::split::{parse, yen};
use presentation::ui::*;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

/// 2027年の決算書
pub fn fill(window: &AppWindow) {
    let part = |name: &str, opening: &str, amount: &str, rows: &[(&str, &str, &str, &str)]| Part {
        name: name.into(),
        opening: opening.into(),
        amount: amount.into(),
        rows: ModelRc::new(VecModel::from_iter(rows.iter().map(|&(name, formal, opening, amount)| Holding {
            name: name.into(),
            formal: formal.into(),
            opening: opening.into(),
            amount: amount.into(),
            ..Default::default()
        }))),
    };
    let stock = |name: &str, amount, sign: &str, formal: &str, edit| Figure {
        value: 0.0,
        sign: sign.into(),
        formal: formal.into(),
        edit,
        ..figure(name, amount)
    };
    let costs = [
        ("地代家賃", 168_000),
        ("消耗品費", 54_000),
        ("通信費", 48_000),
        ("旅費交通費", 36_000),
        ("水道光熱費", 21_700),
    ];
    let books = Books {
        sales: figure("売上", 2_400_000),
        cost: figure("経費", 327_700),
        costs: ModelRc::new(VecModel::from_iter(costs.map(|(name, amount)| figure(name, amount)))),
        goods: figure("売上原価", 320_000),
        goods_parts: ModelRc::new(VecModel::from(vec![
            stock("年初の在庫", 100_000, "+", "期首商品棚卸高", false),
            stock("仕入", 300_000, "+", "仕入金額", false),
            stock("年末の在庫", 80_000, "−", "期末商品棚卸高", true),
        ])),
        family: figure("専従者給与", 600_000),
        gain: figure("利益", 1_152_300),
        assets: part(
            "資産の部",
            "800,000",
            "1,940,300",
            &[
                ("普通預金", "", "500,000", "708,000"),
                ("商品", "", "100,000", "80,000"),
                ("車両運搬具", "", "200,000", "200,000"),
                ("事業主貸", "", "", "952,300"),
            ],
        ),
        debts: part("負債の部", "30,000", "18,000", &[("未払金", "", "30,000", "18,000")]),
        capital: part(
            "資本の部",
            "770,000",
            "1,922,300",
            &[("元入金", "", "770,000", "770,000"), ("今年の利益", "青色申告特別控除前の所得金額", "", "1,152,300")],
        ),
    };
    books.show(window);
}

/// 損益計算書だけ変えた見本。1=仕入れも家族への給料もない 2=さらに赤字
pub fn plain(window: &AppWindow, kind: i32) {
    let data = window.global::<BooksData>();
    if kind > 0 {
        data.set_uses_stock(false);
        data.set_goods(Figure::default());
        data.set_goods_parts(ModelRc::default());
        data.set_family(Figure::default());
        data.set_gain(figure("利益", if kind == 2 { -127_700 } else { 2_072_300 }));
    }
    if kind == 2 {
        data.set_sales(figure("売上", 200_000));
    }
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
    Figure { name: name.into(), amount: yen(amount).into(), value: amount as f32, account: -1, ..Default::default() }
}

impl Books {
    /// いま画面に入っている金額
    pub fn read(window: &AppWindow) -> Self {
        let data = window.global::<BooksData>();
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

    pub fn show(&self, window: &AppWindow) {
        let data = window.global::<BooksData>();
        let accounts: Vec<_> = window.global::<AccountData>().get_accounts().iter().collect();
        // 見本の行は名前だけなので、押すと開く科目を名前から探す
        let find = |name: &str| accounts.iter().position(|a| a.name == name).map_or(-1, |i| i as i32);
        let link = |f: Figure| Figure { account: find(&f.name), ..f };
        let links = |f: ModelRc<Figure>| ModelRc::new(VecModel::from_iter(f.iter().map(link)));
        let part = |p: Part| {
            let rows = p.rows.iter().map(|h| Holding { account: find(&h.name), ..h });
            Part { rows: ModelRc::new(VecModel::from_iter(rows)), ..p }
        };
        let b = self.clone();
        data.set_sales(link(b.sales));
        data.set_cost(link(b.cost));
        data.set_costs(links(b.costs));
        data.set_uses_stock(b.goods.value > 0.0);
        data.set_goods(link(b.goods));
        data.set_goods_parts(links(b.goods_parts));
        data.set_family(link(b.family));
        data.set_gain(link(b.gain));
        data.set_assets(part(b.assets));
        data.set_debts(part(b.debts));
        data.set_capital(part(b.capital));
    }

    /// 仕訳を足し合わせて作る
    pub fn sum(window: &AppWindow, opening: &Entry, entries: &[Entry]) -> Self {
        let accounts: Vec<_> = window.global::<AccountData>().get_accounts().iter().collect();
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
