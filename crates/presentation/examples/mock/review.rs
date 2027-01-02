//! 承認待ちの見本。操作で中身を変え、描き直す
use super::{chat, mistake, split::*};
use application::Purse;
use presentation::{
    review::layout::{self, Asking},
    ui::*,
};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel, Weak};
use std::{cell::RefCell, rc::Rc};

const REVIEW: usize = 0;
pub const ADD: usize = 1;
const CHANGE: usize = 2;
const DELETE: usize = 3;

/// 下書き1件。1枚のカードになる
#[derive(Clone)]
pub struct Draft {
    pub id: i32,
    pub kind: usize,
    pub need: Need,
    pub alert: &'static str,
    pub name: String,
    pub partner: String,
    pub date: String,
    pub split: Split,
    /// 変更前の科目
    pub before: String,
    /// 変更前の名前、日付、金額。科目だけの変更なら `None`
    pub was: Option<(&'static str, &'static str, i64)>,
    pub reason: &'static str,
    pub checked: bool,
    /// 同じ領収書と思われるものの枚数
    pub copies: i32,
    /// 空欄に入れた文字が使えなかった理由と、その欄
    pub wrong: Option<(Blank, &'static str)>,
}

impl Draft {
    /// 並べる場所。確認が必要なものは、種類によらず先頭に出す
    pub fn group(&self) -> usize {
        if self.need == Need::None { self.kind } else { REVIEW }
    }
    pub fn same_row(&self, other: &Self) -> bool {
        let key = |d: &Self| {
            (d.group(), d.name.clone(), d.need, d.split.line(), d.before.clone(), d.was.map(|w| w.0), d.date.is_empty())
        };
        key(self) == key(other)
    }
    pub fn card(&self) -> Card {
        let day = |date: &str| SharedString::from(date.trim_start_matches('0').replace("-0", "/").replace('-', "/"));
        let money = |total| match total {
            0 => SharedString::from("金額が不明"),
            _ => format!("{}円", yen(total)).into(),
        };
        let (old_name, old_date, old_total) =
            self.was.unwrap_or((self.name.as_str(), self.date.as_str(), self.split.total()));
        let before = (!self.before.is_empty()).then(|| Split::new(&self.before, old_total));
        let simple = self.split.debits.len() == 1 && self.split.credits.len() == 1;
        let lacks = |l: &(String, i64)| l.0 == UNKNOWN || l.1 == 0;
        let side = |own: &[(String, i64)], other: Option<&[(String, i64)]>| {
            let mut side = layout::card_side(own, other, self.fills() && simple && own[0].0 == UNKNOWN);
            if self.fills() && !simple && own.iter().any(lacks) {
                let line = |(nth, l): (usize, &(String, i64))| CardLine {
                    nth: nth as i32,
                    name: l.0.as_str().into(),
                    amount: if own.len() > 1 { yen(l.1).into() } else { "".into() },
                    no_account: l.0 == UNKNOWN,
                    no_amount: l.1 == 0,
                };
                side.lines = ModelRc::new(VecModel::from_iter(own.iter().enumerate().map(line)));
            }
            if self.need == Need::Fix {
                side.same_amounts = yen(own[0].1).into();
            }
            side
        };
        let gap = (self.split.total() - self.split.credits.iter().map(|l| l.1).sum::<i64>()).abs();
        Card {
            id: self.id,
            kind: self.group() as i32,
            need: self.need,
            twins: ModelRc::new(VecModel::from(self.twins())),
            papers: ModelRc::new(VecModel::from_iter(0..self.copies)),
            copies: self.copies,
            no_amount: self.fills() && simple && self.split.total() == 0,
            no_summary: self.fills() && self.name.is_empty(),
            no_account: self.split.unknown(),
            wrong: self.wrong.map_or("", |w| w.1).into(),
            wrong_at: self.wrong.map_or(Blank::Date, |w| w.0),
            reason: if self.kind == DELETE { self.reason.into() } else { "".into() },
            gap: if self.need == Need::Fix { format!("差 {}円", yen(gap)).into() } else { "".into() },
            no_date: self.fills() && self.date.is_empty(),
            own: self.need != Need::None && self.purse() == Purse::Own,
            alert: self.alert.into(),
            name: self.name.as_str().into(),
            partner: self.partner.as_str().into(),
            date: day(&self.date),
            amount: money(if self.split.debits.iter().any(|l| l.1 == 0) {
                self.split.credits[0].1
            } else {
                self.split.total()
            }),
            debit: side(&self.split.debits, before.as_ref().map(|b| &b.debits[..])),
            credit: side(&self.split.credits, before.as_ref().map(|b| &b.credits[..])),
            paired: before.is_some(),
            old: before.map_or_else(Before::default, |b| Before {
                name: old_name.into(),
                partner: self.partner.as_str().into(),
                date: day(old_date),
                amount: money(b.total()),
                debit: side(&b.debits, Some(&self.split.debits)),
                credit: side(&b.credits, Some(&self.split.credits)),
            }),
            checked: self.checked,
            place: Place::default(),
        }
    }
    /// 登録済みかもしれない、帳簿にある仕訳
    fn twins(&self) -> Vec<Found> {
        let found = |name: String, amount: &str| Found { no: 44, name: name.into(), amount: amount.into() };
        match self.name.as_str() {
            _ if self.need != Need::Twin => vec![],
            "バス代" if self.date == "06-05" => vec![found("6/5 駐車場".into(), "220円")],
            "バス代" if self.date == "06-20" => vec![found("6/19 切手".into(), "220円")],
            "バス代" if self.split.total() == 440 => vec![found("6/12 バス代".into(), "440円")],
            "バス代" => [9, 9, 10, 10, 11, 12].map(|day| found(format!("6/{day} バス代"), "220円")).into(),
            "コピー代" => vec![found("6/10 コピー代".into(), "300円"), found("6/12 切手".into(), "300円")],
            _ => vec![found("6/10 SUICA".into(), "5,000円")],
        }
    }
    /// どこのお金が動いたか
    fn purse(&self) -> Purse {
        let has = |name: &str| self.split.debits.iter().chain(&self.split.credits).any(|l| l.0.starts_with(name));
        if has("事業主") && !has("普通預金") && !has("未払金") { Purse::Own } else { Purse::Business }
    }
    /// カードの上で入れるものか
    fn fills(&self) -> bool {
        [Need::Account, Need::Amount, Need::Date, Need::Summary].contains(&self.need)
    }
    pub fn is(&self, name: &str, month: usize) -> bool {
        self.name == name && self.date.starts_with(&format!("{:02}-", month + 1))
    }
    pub fn uses(&self, account: &str) -> bool {
        self.split.debits.iter().chain(&self.split.credits).any(|l| l.0 == account)
    }
    pub fn rename(&mut self, old: &str, new: &str) {
        self.split.legs().filter(|l| l.0 == old).for_each(|l| l.0 = new.into());
        self.before = rename_in(&self.before, old, new);
    }
    pub fn settle(&mut self) {
        self.need = Need::None;
        self.checked = true;
    }
    pub fn choose(&mut self, account: &str) {
        self.split.legs().filter(|l| l.0 == UNKNOWN).for_each(|l| l.0 = account.into());
        self.advance();
    }
    /// 1か所入れたので、まだ足りなければ次を聞く
    fn advance(&mut self) {
        (self.need, self.alert) = match () {
            () if self.split.unknown() => (Need::Account, "科目が不明"),
            () if self.split.total() == 0 => (Need::Amount, "金額が不明"),
            () if self.date.is_empty() => (Need::Date, "日付が不明"),
            () if self.name.is_empty() => (Need::Summary, "摘要がない"),
            () => return self.settle(),
        };
    }
}

#[derive(Clone)]
pub struct Order {
    pub id: i32,
    pub title: String,
    pub made: &'static str,
    pub drafts: Vec<Draft>,
}

#[derive(Default)]
pub struct State {
    pub orders: Vec<Order>,
    pub current: usize,
    pub next_id: i32,
    /// 帳簿に入れた下書き
    pub done: Vec<Draft>,
}

impl State {
    pub fn drafts(&mut self) -> &mut Vec<Draft> {
        &mut self.orders[self.current].drafts
    }
    pub fn find(&mut self, id: i32) -> &mut Draft {
        self.drafts().iter_mut().find(|d| d.id == id).expect("画面に出ているカード")
    }
    /// 同じ小見出しの下に並んでいるカードの番号
    pub fn row(&mut self, id: i32) -> Vec<i32> {
        let me = self.find(id).clone();
        self.drafts().iter().filter(|d| d.same_row(&me)).map(|d| d.id).collect()
    }
    pub fn add(&mut self, title: &'static str, made: &'static str, rows: Vec<Vec<Draft>>) {
        let id = self.next_id;
        let mut drafts: Vec<_> = rows.into_iter().flatten().collect();
        for d in &mut drafts {
            d.id = self.next_id;
            self.next_id += 1;
        }
        self.orders.push(Order { id, title: title.into(), made, drafts });
    }
    /// 空になった依頼を片付ける
    pub fn tidy(&mut self) {
        self.orders.retain(|o| !o.drafts.is_empty());
        self.current = self.current.min(self.orders.len().saturating_sub(1));
    }
}

/// 画面に出している承認待ち
pub struct Review {
    window: Weak<AppWindow>,
    pub state: RefCell<State>,
}

thread_local! {
    /// 直前に却下する前の依頼と、開いていたタブ
    pub static REJECTED: RefCell<Option<(Vec<Order>, usize)>> = const { RefCell::new(None) };
}

impl Review {
    pub fn new(window: &AppWindow, state: State) -> Rc<Self> {
        Rc::new(Self { window: window.as_weak(), state: RefCell::new(state) })
    }

    /// 中身を変えて、描き直す。`change` は知らせる言葉を返す
    pub fn act(&self, change: &dyn Fn(&mut State) -> String) {
        let mut state = self.state.borrow_mut();
        let notice = change(&mut state);
        state.tidy();
        render(&self.window.unwrap(), &state, &notice);
    }

    /// `keep` に合わないものを却下して、件数と「元に戻す」を知らせる
    fn reject(&self, keep: &dyn Fn(&Draft) -> bool) {
        let old = self.state.borrow();
        let before = (old.orders.clone(), old.current);
        let count = old.orders[old.current].drafts.iter().filter(|d| !keep(d)).count();
        drop(old);
        self.act(&|s| {
            s.drafts().retain(keep);
            String::new()
        });
        self.tell_rejected(before, count);
    }

    fn tell_rejected(&self, before: (Vec<Order>, usize), count: usize) {
        REJECTED.set(Some(before));
        let text = format!("{count}件を却下しました");
        self.window.unwrap().global::<ToastData>().invoke_show(text.into(), true);
    }

    /// 直前に却下したものがあれば、承認待ちに戻す
    pub fn undo(&self) -> bool {
        let Some((orders, current)) = REJECTED.take() else { return false };
        self.act(&|s| {
            (s.orders, s.current) = (orders.clone(), current);
            String::new()
        });
        true
    }

    pub fn draw(&self) {
        render(&self.window.unwrap(), &self.state.borrow(), "");
    }
}

fn partner(name: &str) -> &'static str {
    match name {
        "ガス代" => "みほんガス",
        "電気代" => "みほん電力",
        "携帯電話" => "みほんモバイル",
        "売上" => "あおば商事",
        "プリンターのインク" => "みほん文具",
        _ => "",
    }
}

/// `count` 件を1年に散らす。`swing` は金額の変わり幅
pub fn spread(
    name: &str,
    accounts: &str,
    reason: &'static str,
    count: i32,
    day: i32,
    base: i64,
    swing: i64,
) -> Vec<Draft> {
    let row = |i: i32| Draft {
        id: 0,
        kind: ADD,
        need: Need::None,
        alert: "",
        name: name.into(),
        partner: partner(name).into(),
        date: format!("{:02}-{:02}", 1 + i * 12 / count, if count > 12 { day + (i % 2) * 14 } else { day }),
        split: Split::new(accounts, base + (i64::from(i) * 7 % 5) * swing),
        before: String::new(),
        was: None,
        reason,
        checked: true,
        copies: 0,
        wrong: None,
    };
    (0..count).map(row).collect()
}

fn asking(need: Need, alert: &'static str, mut drafts: Vec<Draft>) -> Vec<Draft> {
    for d in &mut drafts {
        (d.need, d.alert, d.checked) = (need, alert, false);
    }
    drafts
}

pub fn gas() -> Vec<Vec<Draft>> {
    let amounts = [6480, 6920, 6150, 5380, 4610, 3890, 3420, 3180, 3350, 4070, 5240, 6130];
    let mut drafts = spread("ガス代", "水道光熱費 / 普通預金", "チャットで頼まれた分", 12, 18, 0, 0);
    drafts.iter_mut().zip(amounts).for_each(|(d, a)| d.split.legs().for_each(|l| l.1 = a));
    vec![drafts]
}

pub fn card() -> Vec<Vec<Draft>> {
    let mut power = spread("電気代", "水道光熱費 / 未払金", "去年も同じ科目", 12, 13, 5200, 310);
    let mut gap = power.remove(10);
    gap.split.legs().for_each(|l| l.1 = 0);
    gap.reason = "ほかの月は毎月ある";
    let mut twice = spread("モバイルSUICA", "旅費交通費 / 未払金", "6/10 SUICA 5,000円が帳簿にある", 1, 10, 5000, 0);
    twice[0].date = "06-10".into();
    let mut extra = spread("SUICA", "旅費交通費 / 未払金", "6/10 SUICA 5,000円が2件ある", 1, 10, 5000, 0);
    (extra[0].kind, extra[0].checked, extra[0].date) = (DELETE, false, "06-10".into());
    vec![
        asking(
            Need::Account,
            "科目が不明",
            spread("オンラインストア", "科目が不明 / 未払金", "買った物が書かれていない", 8, 16, 1850, 640),
        ),
        asking(Need::Twin, "登録済みかも？", twice),
        asking(Need::Amount, "金額が不明", vec![gap]),
        power,
        spread("携帯電話", "通信費 / 未払金", "去年も同じ科目", 12, 20, 4980, 0),
        spread("モバイルSUICA", "旅費交通費 / 未払金", "去年も同じ科目", 24, 3, 3000, 500),
        spread("サーバー代", "通信費 / 未払金", "去年も同じ科目", 12, 5, 1320, 0),
        spread("高速道路", "旅費交通費 / 未払金", "ETCの利用分", 9, 22, 1280, 410),
        spread("書籍", "消耗品費 / 未払金", "書店での買い物", 7, 11, 1980, 330),
        spread("プリンターのインク", "消耗品費 / 未払金", "文具店での買い物", 1, 14, 3280, 0),
        spread("宅配便", "荷造運賃 / 未払金", "配送会社への支払い", 1, 19, 1150, 0),
        spread("ドメイン更新", "通信費 / 未払金", "去年も同じ科目", 1, 23, 1628, 0),
        spread("名刺", "広告宣伝費 / 未払金", "印刷会社での買い物", 1, 27, 2480, 0),
        extra,
    ]
}

/// 欄が埋まっていても承認できない、特別なもの
pub fn special() -> Vec<Vec<Draft>> {
    let one = |name, accounts, month: &str, amount| {
        let mut row = spread(name, accounts, "", 1, 12, amount, 0);
        row[0].date = format!("{month}-12");
        row
    };
    let mut copies = one("みほん文具", "消耗品費 / 事業主借", "06", 1200);
    copies[0].copies = 2;
    vec![
        asking(Need::Twin, "登録済みかも？", one("モバイルSUICA", "旅費交通費 / 未払金", "06", 5000)),
        asking(Need::Copies, "同じ領収書と思われるものが2枚あります", copies),
    ]
}

/// 登録済みかもしれないものの束。相手の仕訳は、それぞれ違う
pub fn pile() -> Vec<Vec<Draft>> {
    let mut rows = spread("バス代", "旅費交通費 / 未払金", "", 3, 5, 220, 0);
    for (row, date) in rows.iter_mut().zip(["06-05", "06-12", "06-20"]) {
        row.date = date.into();
    }
    rows[1].split.legs().for_each(|l| l.1 = 440);
    vec![asking(Need::Twin, "登録済みかも？", rows)]
}

/// 登録済みかもしれない仕訳が、2件以上あるもの
pub fn twins() -> Vec<Vec<Draft>> {
    let one = |name, accounts, amount| {
        let mut row = spread(name, accounts, "", 1, 12, amount, 0);
        row[0].date = "06-12".into();
        row
    };
    vec![
        asking(Need::Twin, "登録済みかも？", one("コピー代", "消耗品費 / 未払金", 300)),
        asking(Need::Twin, "登録済みかも？", one("バス代", "旅費交通費 / 未払金", 220)),
    ]
}

/// 領収書。食事は仕事のものか分からず、払ったところもばらばら
pub fn papers() -> Vec<Vec<Draft>> {
    let one = |name: &str, accounts: &str, date: &str, amount| {
        let mut row = spread(name, accounts, "", 1, 1, amount, 0);
        row[0].date = date.into();
        row
    };
    vec![
        asking(Need::Date, "日付が不明", one("コピー用紙", "消耗品費 / 事業主借", "", 1030)),
        asking(Need::Account, "科目が不明", one("みほん食堂", "科目が不明 / 未払金", "06-14", 2400)),
        asking(Need::Account, "科目が不明", one("みほん食堂", "科目が不明 / 事業主借", "06-12", 1200)),
        asking(Need::Account, "科目が不明", one("みほんカフェ", "科目が不明 / 事業主借", "06-18", 600)),
        asking(Need::Account, "科目が不明", one("", "科目が不明 / 事業主借", "", 0)),
    ]
}

/// めったに出ないもの
pub fn rare() -> Vec<Vec<Draft>> {
    let one = |name, accounts, amount| {
        let mut row = spread(name, accounts, "", 1, 12, amount, 0);
        row[0].date = "06-12".into();
        row
    };
    vec![
        asking(Need::Account, "科目が不明", one("備品とお茶", "消耗品費 3000 + 科目が不明 500 / 普通預金", 3500)),
        asking(Need::Amount, "金額が不明", one("売上", "普通預金 29560 + 支払手数料 0 / 売掛金", 30_000)),
        asking(Need::Fix, "借方と貸方が合わない", one("コピー用紙", "消耗品費 1030 / 普通預金 1300", 0)),
        asking(Need::Alien, "事業と関係ないお金", one("スーパー", "事業主貸 / 事業主借", 3200)),
    ]
}

/// 帳簿の見直し。変更だけが並ぶ
pub fn fixes() -> Vec<Vec<Draft>> {
    let mut parking = spread("駐車場", "地代家賃 / 未払金", "去年は地代家賃になっている", 6, 8, 3000, 0);
    for d in &mut parking {
        (d.kind, d.before) = (CHANGE, "旅費交通費 / 未払金".into());
    }
    let fix = |name, accounts, amount, before: &str, was| {
        let mut one = spread(name, accounts, "去年と違う", 1, 20, amount, 0);
        (one[0].kind, one[0].before, one[0].was) = (CHANGE, before.into(), Some(was));
        one[0].date = "06-20".into();
        one
    };
    vec![
        parking,
        fix(
            "プリンターのインク",
            "消耗品費 / 普通預金",
            5280,
            "消耗品費 / 普通預金 5280 + 仕入 1",
            ("プリンターのインク", "06-20", 5281),
        ),
        fix("電気代", "水道光熱費 / 普通預金", 7076, "接待交際費 / 普通預金", ("電気代", "06-20", 7076)),
        fix("ガス代", "水道光熱費 / 普通預金", 4902, "水道光熱費 / 普通預金", ("ガス", "06-13", 4902)),
    ]
}

pub fn bank() -> Vec<Vec<Draft>> {
    vec![
        asking(
            Need::Account,
            "科目が不明",
            spread("フリコミ ヤマダ", "普通預金 / 科目が不明", "売上か個人のお金か不明", 2, 9, 30000, 0),
        ),
        spread(
            "つきみデザイン",
            "外注工賃 50000 + 支払手数料 440 / 普通預金",
            "振込の額から、手数料を分けた",
            3,
            30,
            50_440,
            0,
        ),
        spread("売上", "普通預金 / 売上", "あおば商事からの振込", 12, 25, 400_000, 0),
        spread("家賃", "地代家賃 / 普通預金", "去年も同じ科目", 12, 27, 80_000, 0),
        spread("水道代", "水道光熱費 / 普通預金", "去年も同じ科目", 6, 15, 4400, 260),
        spread("カード引き落とし", "未払金 / 普通預金", "カード明細の合計と一致", 12, 10, 24_000, 1900),
        spread("生活費", "事業主貸 / 普通預金", "個人の口座への振替", 12, 28, 200_000, 0),
    ]
}

pub fn wire(window: &AppWindow, review: &Rc<Review>) {
    layout::wire(window);
    let data = window.global::<ReviewData>();
    let r = review.clone();
    data.on_show(move |i| {
        r.act(&|s| {
            s.current = i as usize;
            String::new()
        });
    });
    let r = review.clone();
    data.on_rename(move |i, title| {
        r.act(&|s| {
            s.orders[i as usize].title = title.trim().into();
            String::new()
        });
    });
    let r = review.clone();
    data.on_toggle(move |id| {
        r.act(&|s| {
            s.find(id).checked ^= true;
            String::new()
        });
    });
    let r = review.clone();
    data.on_check_all(move |on| {
        r.act(&|s| {
            // まとめて選ぶときは、削除を含めない
            s.drafts().iter_mut().filter(|d| [ADD, CHANGE].contains(&d.group())).for_each(|d| d.checked = on);
            String::new()
        });
    });
    let r = review.clone();
    data.on_check_bundle(move |id, on| {
        r.act(&|s| {
            let row = s.row(id);
            s.drafts().iter_mut().filter(|d| row.contains(&d.id)).for_each(|d| d.checked = on);
            String::new()
        });
    });
    let weak = window.as_weak();
    data.on_close_editor(move || {
        let window = weak.unwrap();
        window.global::<ReviewData>().set_editing(-1);
        layout::arrange(&window, true);
    });
    let weak = window.as_weak();
    data.on_open_bundle(move |key| {
        let window = weak.unwrap();
        window.global::<ReviewData>().set_editing(-1);
        window.global::<ReviewData>().set_open(key);
        layout::arrange(&window, true);
    });
    let r = review.clone();
    data.on_reject(move |id| r.reject(&|d| d.id != id));
    let r = review.clone();
    data.on_reject_bundle(move |id| {
        let row = r.state.borrow_mut().row(id);
        r.reject(&|d| !row.contains(&d.id));
    });
    let r = review.clone();
    data.on_reject_twins(move || r.reject(&|d| d.need != Need::Twin));
    let r = review.clone();
    data.on_reject_part(move |i| {
        let mut purses: Vec<_> =
            r.state.borrow_mut().drafts().iter().filter(|d| d.need != Need::None).map(Draft::purse).collect();
        purses.sort();
        purses.dedup();
        r.reject(&|d| !d.split.unknown() || d.purse() != purses[i as usize]);
    });
    let r = review.clone();
    data.on_reject_set(move || r.reject(&|_| false));
    let choose = |s: &mut State, ids: &[i32], name: &str| {
        match name {
            "科目を選ぶ" => return String::new(),
            _ => s.drafts().iter_mut().filter(|d| ids.contains(&d.id)).for_each(|d| d.choose(name)),
        }
        format!("{}件を「{name}」にしました", ids.len())
    };
    let r = review.clone();
    let names = chosen(window);
    data.on_choose_account(move |id, _, _, account| r.act(&|s| choose(s, &[id], &names(account))));
    let r = review.clone();
    let names = chosen(window);
    data.on_choose_bundle(move |id, _, account| {
        r.act(&|s| {
            let row = s.row(id);
            choose(s, &row, &names(account))
        });
    });
    let r = review.clone();
    data.on_settle(move |id| {
        r.act(&|s| {
            s.find(id).settle();
            "確認済みにしました".into()
        });
    });
    // 同じ領収書と思われるもの。見本では、1件を枚数ぶんとして数えている
    let keep = |r: Rc<Review>, all: bool| {
        move |id| {
            let before = (r.state.borrow().orders.clone(), r.state.borrow().current);
            let copies = r.state.borrow_mut().find(id).copies;
            r.act(&|s| {
                let mut d = s.find(id).clone();
                let more = if all { d.copies - 1 } else { 0 };
                d.copies = 0;
                d.advance();
                *s.find(id) = d.clone();
                for _ in 0..more {
                    d.id = s.next_id;
                    s.next_id += 1;
                    s.drafts().push(d.clone());
                }
                String::new()
            });
            if !all {
                r.tell_rejected(before, copies as usize - 1);
            }
        }
    };
    data.on_keep_one(keep(review.clone(), false));
    data.on_keep_copies(keep(review.clone(), true));
    let r = review.clone();
    data.on_fill(move |id, blank, _, text| {
        r.act(&|s| {
            let d = s.find(id);
            d.wrong = None;
            match blank {
                Blank::Summary => d.name = text.to_string(),
                Blank::Date => match month_day(&text) {
                    Some((month, day)) => d.date = format!("{month:02}-{day:02}"),
                    None => d.wrong = Some((blank, "日付を確かめてください(例: 6/13)")),
                },
                _ => match parse(&text) {
                    Some(amount) => d.split.legs().filter(|l| l.1 == 0).for_each(|l| l.1 = amount),
                    None => d.wrong = Some((blank, "金額は1円以上の整数で入れてください")),
                },
            }
            if d.wrong.is_some() {
                return String::new();
            }
            d.advance();
            match blank {
                Blank::Summary => "摘要を入れました",
                Blank::Date => "日付を入れました",
                _ => "金額を入れました",
            }
            .into()
        });
    });
    // 打った文字は、欄から離れたときに入れる
    let typed = Rc::new(RefCell::new(None));
    let t = typed.clone();
    data.on_type_blank(move |id, blank, nth, text| {
        t.replace((!text.trim().is_empty()).then_some((id, blank, nth, text)));
    });
    let weak = window.as_weak();
    window.global::<Data>().on_keep_typed(move || {
        let text = typed.take();
        if let Some((id, blank, nth, text)) = text {
            weak.unwrap().global::<ReviewData>().invoke_fill(id, blank, nth, text);
        }
    });
    let (toast, r) = (window.as_weak(), review.clone());
    data.on_approve(move || {
        r.act(&|s| {
            let picked = |d: &Draft| d.need == Need::None && d.checked;
            let (done, rest): (Vec<_>, Vec<_>) = s.drafts().drain(..).partition(picked);
            *s.drafts() = rest;
            toast.unwrap().global::<ToastData>().invoke_show(format!("{}件を承認しました", done.len()).into(), false);
            s.done.extend(done);
            String::new()
        });
        REJECTED.take();
    });
    let (weak, r) = (window.as_weak(), review.clone());
    data.on_edit(move |id| {
        let window = weak.unwrap();
        let data = window.global::<ReviewData>();
        let mut state = r.state.borrow_mut();
        let d = state.find(id);
        data.set_form(DraftForm {
            date: d.card().date,
            summary: d.name.as_str().into(),
            partner: d.partner.as_str().into(),
            reason: d.reason.into(),
        });
        show_split(&window, &d.split);
        data.set_form_error("".into());
        data.set_editing(id);
        layout::arrange(&window, true);
    });
    let r = review.clone();
    let weak = window.as_weak();
    data.on_save(move || {
        let window = weak.unwrap();
        let data = window.global::<ReviewData>();
        let form = data.get_form();
        let Some((month, day)) = month_day(&form.date) else {
            data.set_form_error("日付は 7/31 の形で".into());
            return;
        };
        let split = match read_split(&window) {
            Ok(split) => split,
            Err(e) => {
                data.set_form_error(e.into());
                return;
            }
        };
        let id = data.get_editing();
        data.set_editing(-1);
        r.act(&|s| {
            let d = s.find(id);
            d.split = split.clone();
            if d.need == Need::Account && !d.split.unknown() {
                d.settle();
            }
            (d.date, d.name) = (format!("{month:02}-{day:02}"), form.summary.to_string());
            d.partner = form.partner.to_string();
            "1件を直しました".into()
        });
        layout::show_moved(&window, id);
    });
    let r = review.clone();
    let weak = window.as_weak();
    data.on_switch_side(move |id, credit, account| {
        let window = weak.unwrap();
        let name = window.global::<AccountData>().get_accounts().row_data(account as usize).unwrap().name;
        r.act(&|s| {
            let row = s.row(id);
            for d in s.drafts().iter_mut().filter(|d| row.contains(&d.id)) {
                let side = if credit { &mut d.split.credits } else { &mut d.split.debits };
                side[0].0 = name.to_string();
            }
            format!("{}件の科目を変えました", row.len())
        });
        layout::reveal(&window, id);
    });
    let r = review.clone();
    let weak = window.as_weak();
    data.on_open_set(move |set| {
        // 見本の依頼は、どれも2027年の分
        weak.unwrap().global::<YearData>().invoke_switch_year(2027);
        weak.unwrap().set_page(Page::Review);
        r.act(&|s| {
            s.current = s.orders.iter().position(|o| set == o.id).unwrap_or(s.current);
            String::new()
        });
    });
    let (weak, r) = (window.as_weak(), review.clone());
    window.global::<MistakeData>().on_open_draft(move |row, month| {
        let window = weak.unwrap();
        let data = window.global::<ReviewData>();
        let rule = window.global::<MistakeData>().get_rules().row_data(row as usize).unwrap();
        r.act(&|s| {
            let hit = |d: &Draft| d.need != Need::Amount && d.is(&rule.name, month as usize);
            if let Some(i) = s.orders.iter().position(|o| o.drafts.iter().any(hit)) {
                s.current = i;
                data.set_focus(s.drafts().iter().find(|d| hit(d)).unwrap().id);
            }
            String::new()
        });
        layout::reveal(&window, data.get_focus());
        window.set_page(Page::Review);
    });
}

/// 選んだ科目の名前
fn chosen(window: &AppWindow) -> impl Fn(i32) -> String + 'static {
    let weak = window.as_weak();
    move |id| {
        let account = weak.unwrap().global::<AccountData>().get_accounts().row_data(id as usize);
        account.map_or("科目を選ぶ".into(), |a| a.name.into())
    }
}

fn render(window: &AppWindow, state: &State, notice: &str) {
    let data = window.global::<ReviewData>();
    let asking = |o: &Order| o.drafts.iter().filter(|d| d.need != Need::None).map(|d| d.copies.max(1)).sum();
    let request = |o: &Order| Request {
        title: o.title.as_str().into(),
        made: o.made.into(),
        count: o.drafts.iter().map(|d| d.copies.max(1)).sum(),
        asking: asking(o),
    };
    // 数が同じなら作り直さない
    if data.get_requests().row_count() == state.orders.len() {
        update(&data.get_requests(), state.orders.iter().map(request));
    } else {
        data.set_requests(ModelRc::new(VecModel::from_iter(state.orders.iter().map(request))));
    }
    data.set_request(state.current as i32);
    data.set_waiting(state.orders.iter().flat_map(|o| &o.drafts).map(|d| d.copies.max(1)).sum());
    let drafts = state.orders.get(state.current).map_or(&[][..], |o| &o.drafts);
    let groups = [REVIEW, ADD, CHANGE, DELETE].map(|g| group(drafts.iter().filter(|d| d.group() == g)));
    data.set_all_checked(
        groups[ADD].count + groups[CHANGE].count > 0 && groups[ADD].all_checked && groups[CHANGE].all_checked,
    );
    data.set_picked(drafts.iter().filter(|d| d.need == Need::None && d.checked).count() as i32);
    data.set_notice(notice.into());

    // 見本のチャットと、締めるときに知らせる残りの件数は、2027年の分
    let last = window.global::<YearData>().get_year() == 2027;
    if last {
        chat::show_waiting(window, state);
    }

    // ミスチェックの「承認待ち」「抜け」「済」を、下書きの今の状態に合わせる
    for rule in window.global::<MistakeData>().get_rules().iter() {
        for m in 0..rule.months.row_count() {
            let waiting =
                state.orders.iter().flat_map(|o| &o.drafts).any(|d| d.need != Need::Amount && d.is(&rule.name, m));
            let done = state.done.iter().any(|d| d.is(&rule.name, m));
            let now = match rule.months.row_data(m).unwrap() {
                2 | 3 if waiting => 2,
                2 | 3 if done => 1,
                2 => 3,
                other => other,
            };
            put(&rule.months, m, now);
        }
    }
    mistake::count_missing(window);

    layout::put_groups(window, groups.to_vec());
}

/// 同じ名前のカードを、日付の順に並べてまとめる
fn group<'a>(drafts: impl Iterator<Item = &'a Draft>) -> Group {
    let mut rows: Vec<Vec<&Draft>> = vec![];
    for d in drafts {
        match rows.iter_mut().find(|r| r[0].same_row(d)) {
            Some(r) => r.push(d),
            None => rows.push(vec![d]),
        }
    }
    let bundle = |r: &mut Vec<&Draft>| {
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let amounts: Vec<_> = r.iter().map(|d| [d.split.total(), d.was.map_or(d.split.total(), |w| w.2)]).collect();
        let simple = r.iter().all(|d| d.split.debits.len() == 1 && d.split.credits.len() == 1);
        let names = [r[0].name.as_str(), r[0].was.map_or(r[0].name.as_str(), |w| w.0)];
        let cards = r.iter().map(|d| d.card()).collect();
        let unknown = r.iter().filter(|d| d.split.unknown()).count() as i32;
        let reason = if r[0].kind == DELETE { "" } else { r[0].reason };
        let bundle = layout::bundle(names, reason, simple, cards, &amounts);
        Asking { purse: r[0].purse(), unknown, bundle }
    };
    rows.sort_by_key(|r| r.len() == 1);
    let asks = rows.first().is_some_and(|r| r[0].group() == REVIEW);
    let rows: Vec<_> = rows.iter_mut().map(bundle).collect();
    let (parts, bundles) =
        if asks { layout::split(rows) } else { (vec![], rows.into_iter().map(|a| a.bundle).collect()) };
    Group {
        count: bundles.iter().map(layout::count).sum(),
        twins: bundles.iter().filter(|b| b.face.need == Need::Twin).map(|b| b.count).sum(),
        parts: ModelRc::new(VecModel::from(parts)),
        all_checked: bundles.iter().all(|b| b.picked == b.count),
        bundles: ModelRc::new(VecModel::from(bundles)),
        height: 0.0,
        pair: false,
    }
}

fn update<T: Clone + PartialEq + 'static>(model: &ModelRc<T>, rows: impl Iterator<Item = T>) {
    rows.enumerate().for_each(|(i, row)| put(model, i, row));
}

pub fn put<T: Clone + PartialEq + 'static>(model: &ModelRc<T>, i: usize, row: T) {
    if model.row_data(i).as_ref() != Some(&row) {
        model.set_row_data(i, row);
    }
}
