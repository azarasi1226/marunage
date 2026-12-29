//! 画面のモック。データは架空で、帳簿は開かない。
//! 引数で最初の画面を選べる: mock.exe 画面 タブ チャット(0/1) 入力欄(0/1) 選んだ行 明るい配色(0/1) 依頼 AI(0/1/2) 損益の見本(0/1/2) 年(0=2027 1=2028)
//! AIは 0=なし 1=あり 2=なしで下書きが残っている
#![cfg_attr(windows, windows_subsystem = "windows")]
use slint::{ComponentHandle, Model, ModelRc, Timer, VecModel};
use std::{cell::RefCell, rc::Rc, time::Duration};

#[path = "mock/accounts.rs"]
mod accounts;
#[path = "mock/years.rs"]
mod years;
use years::Books;

use presentation::ui::*;

const REVIEW: usize = 0;
const ADD: usize = 1;
const CHANGE: usize = 2;
const DELETE: usize = 3;
const UNKNOWN: &str = "科目が不明";

#[derive(Clone, Copy, PartialEq)]
enum Need {
    None,
    Account,
    Duplicate,
    Month,
}

/// 借方と貸方。どちらも科目がいくつでもよく、合計は同じ
#[derive(Clone, PartialEq)]
struct Split {
    debits: Vec<(String, i64)>,
    credits: Vec<(String, i64)>,
}

impl Split {
    /// `外注工賃 50000 + 支払手数料 440 / 普通預金` を読む。金額を書かない科目は `total` になる
    fn new(text: &str, total: i64) -> Self {
        let side = |s: &str| {
            let leg = |l: &str| match l.split_once(' ') {
                Some((name, amount)) => (name.into(), amount.parse().expect("金額")),
                None => (l.into(), total),
            };
            s.split(" + ").map(leg).collect()
        };
        let (debits, credits) = text.split_once(" / ").expect("借方と貸方");
        Self { debits: side(debits), credits: side(credits) }
    }
    fn total(&self) -> i64 {
        self.debits.iter().map(|l| l.1).sum()
    }
    fn legs(&mut self) -> impl Iterator<Item = &mut (String, i64)> {
        self.debits.iter_mut().chain(&mut self.credits)
    }
    fn unknown(&self) -> bool {
        self.debits.iter().chain(&self.credits).any(|l| l.0 == UNKNOWN)
    }
    /// 1行で書く
    fn line(&self) -> String {
        let side = |legs: &[(String, i64)]| legs.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join(" + ");
        format!("{} / {}", side(&self.debits), side(&self.credits))
    }
    /// カードで、科目が1対1のときより増える行の数
    fn extra_lines(&self) -> i32 {
        (self.debits.len() + self.credits.len()) as i32 - 2
    }
}

/// `before` は変更前の科目。同じなら出さない
fn card_side(legs: &[(String, i64)], before: Option<&[(String, i64)]>) -> CardSide {
    let names = |legs: &[(String, i64)]| legs.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join("\n");
    let amounts = || legs.iter().map(|l| yen(l.1)).collect::<Vec<_>>().join("\n");
    CardSide {
        names: names(legs).into(),
        amounts: if legs.len() > 1 { amounts().into() } else { "".into() },
        before: before.map(names).filter(|b| *b != names(legs)).unwrap_or_default().into(),
        unknown: legs.len() == 1 && legs[0].0 == UNKNOWN,
    }
}

/// 下書き1件。1枚のカードになる
#[derive(Clone)]
struct Draft {
    id: i32,
    kind: usize,
    need: Need,
    alert: &'static str,
    name: String,
    date: String,
    split: Split,
    before: String,
    reason: &'static str,
    checked: bool,
}

impl Draft {
    /// 並べる場所。確認が必要なものは、種類によらず先頭に出す
    fn group(&self) -> usize {
        if self.need == Need::None { self.kind } else { REVIEW }
    }
    fn same_row(&self, other: &Self) -> bool {
        (self.group(), &self.name, self.need as i32) == (other.group(), &other.name, other.need as i32)
    }
    fn card(&self) -> Card {
        let before = (!self.before.is_empty()).then(|| Split::new(&self.before, 0));
        Card {
            id: self.id,
            kind: self.group() as i32,
            need: self.need as i32,
            twin: if self.need == Need::Duplicate { "6/10 SUICA".into() } else { "".into() },
            paper: false,
            alert: self.alert.into(),
            name: self.name.as_str().into(),
            date: self.date.trim_start_matches('0').replace("-0", "/").replace('-', "/").into(),
            amount: yen(self.split.total()).into(),
            debit: card_side(&self.split.debits, before.as_ref().map(|b| &b.debits[..])),
            credit: card_side(&self.split.credits, before.as_ref().map(|b| &b.credits[..])),
            checked: self.checked,
        }
    }
    fn is(&self, name: &str, month: usize) -> bool {
        self.name == name && self.date.starts_with(&format!("{:02}-", month + 1))
    }
    fn uses(&self, account: &str) -> bool {
        self.split.debits.iter().chain(&self.split.credits).any(|l| l.0 == account)
    }
    fn rename(&mut self, old: &str, new: &str) {
        self.split.legs().filter(|l| l.0 == old).for_each(|l| l.0 = new.into());
        self.before = rename_in(&self.before, old, new);
    }
    fn settle(&mut self) {
        self.need = Need::None;
        self.checked = true;
    }
    fn choose(&mut self, account: &str) {
        self.split.legs().filter(|l| l.0 == UNKNOWN).for_each(|l| l.0 = account.into());
        self.settle();
    }
}

/// `水道光熱費 / 普通預金` の中の科目の名前を直す
fn rename_in(line: &str, old: &str, new: &str) -> String {
    line.split(' ').map(|word| if word == old { new } else { word }).collect::<Vec<_>>().join(" ")
}

struct Order {
    id: i32,
    title: String,
    made: &'static str,
    drafts: Vec<Draft>,
}

struct State {
    orders: Vec<Order>,
    current: usize,
    next_id: i32,
    /// 帳簿に入れた下書き
    done: Vec<Draft>,
}

impl State {
    fn drafts(&mut self) -> &mut Vec<Draft> {
        &mut self.orders[self.current].drafts
    }
    fn find(&mut self, id: i32) -> &mut Draft {
        self.drafts().iter_mut().find(|d| d.id == id).expect("画面に出ているカード")
    }
    /// 同じ小見出しの下に並んでいるカードの番号
    fn row(&mut self, id: i32) -> Vec<i32> {
        let me = self.find(id).clone();
        self.drafts().iter().filter(|d| d.same_row(&me)).map(|d| d.id).collect()
    }
    fn add(&mut self, title: &'static str, made: &'static str, rows: Vec<Vec<Draft>>) {
        let id = self.next_id;
        let mut drafts: Vec<_> = rows.into_iter().flatten().collect();
        for d in &mut drafts {
            d.id = self.next_id;
            self.next_id += 1;
        }
        self.orders.push(Order { id, title: title.into(), made, drafts });
    }
    /// 空になった依頼を片付ける
    fn tidy(&mut self) {
        self.orders.retain(|o| !o.drafts.is_empty());
        self.current = self.current.min(self.orders.len().saturating_sub(1));
    }
}

/// `count` 件を1年に散らす。`swing` は金額の変わり幅
fn spread(name: &str, accounts: &str, reason: &'static str, count: i32, day: i32, base: i64, swing: i64) -> Vec<Draft> {
    let row = |i: i32| Draft {
        id: 0,
        kind: ADD,
        need: Need::None,
        alert: "",
        name: name.into(),
        date: format!("{:02}-{:02}", 1 + i * 12 / count, if count > 12 { day + (i % 2) * 14 } else { day }),
        split: Split::new(accounts, base + (i64::from(i) * 7 % 5) * swing),
        before: String::new(),
        reason,
        checked: true,
    };
    (0..count).map(row).collect()
}

fn asking(need: Need, alert: &'static str, mut drafts: Vec<Draft>) -> Vec<Draft> {
    for d in &mut drafts {
        (d.need, d.alert, d.checked) = (need, alert, false);
    }
    drafts
}

fn gas() -> Vec<Vec<Draft>> {
    let amounts = [6480, 6920, 6150, 5380, 4610, 3890, 3420, 3180, 3350, 4070, 5240, 6130];
    let mut drafts = spread("ガス代", "水道光熱費 / 普通預金", "チャットで頼まれた分", 12, 18, 0, 0);
    drafts.iter_mut().zip(amounts).for_each(|(d, a)| d.split.legs().for_each(|l| l.1 = a));
    vec![drafts]
}

fn card() -> Vec<Vec<Draft>> {
    let mut power = spread("電気代", "水道光熱費 / 未払金", "去年も同じ科目", 12, 13, 5200, 310);
    let mut gap = power.remove(10);
    gap.split.legs().for_each(|l| l.1 = 0);
    gap.reason = "ほかの月は毎月ある";
    let mut twice = spread("モバイルSUICA", "旅費交通費 / 未払金", "6/10 SUICA 5,000円が帳簿にある", 1, 10, 5000, 0);
    twice[0].date = "06-10".into();
    let mut parking = spread("駐車場", "地代家賃 / 未払金", "去年は地代家賃になっている", 6, 8, 3000, 0);
    for d in &mut parking {
        (d.kind, d.before) = (CHANGE, "旅費交通費 / 未払金".into());
    }
    let mut extra = spread("SUICA", "旅費交通費 / 未払金", "6/10 SUICA 5,000円が2件ある", 1, 10, 5000, 0);
    (extra[0].kind, extra[0].checked, extra[0].date) = (DELETE, false, "06-10".into());
    vec![
        asking(
            Need::Account,
            "科目が不明",
            spread("オンラインストア", "科目が不明 / 未払金", "買った物が書かれていない", 8, 16, 1850, 640),
        ),
        asking(Need::Duplicate, "二重かも", twice),
        asking(Need::Month, "抜けている", vec![gap]),
        power,
        spread("携帯電話", "通信費 / 未払金", "去年も同じ科目", 12, 20, 4980, 0),
        spread("モバイルSUICA", "旅費交通費 / 未払金", "去年も同じ科目", 24, 3, 3000, 500),
        spread("サーバー代", "通信費 / 未払金", "去年も同じ科目", 12, 5, 1320, 0),
        spread("高速道路", "旅費交通費 / 未払金", "ETCの利用分", 9, 22, 1280, 410),
        spread("書籍", "消耗品費 / 未払金", "書店での買い物", 7, 11, 1980, 330),
        parking,
        extra,
    ]
}

fn bank() -> Vec<Vec<Draft>> {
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

/// 画面ファイルを直すと画面は作り直され、Rustから最後に入れた値だけが戻る。
/// 開いていた画面などに戻れるよう、いまの値を入れ直しておく(`mise run live` のときだけ)
fn keep_screen(window: &AppWindow) -> Option<Timer> {
    option_env!("SLINT_LIVE_PREVIEW")?;
    let weak = window.as_weak();
    let timer = Timer::default();
    window.invoke_is_new();
    let mut size: Option<slint::PhysicalSize> = None;
    let mut maximized = false;
    let mut wait = 0;
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
        let window = weak.unwrap();
        // 作り直されると窓の大きさも変わるので戻す。戻り切るまでは覚え直さない
        if window.invoke_is_new() {
            if let Some(size) = size {
                window.window().set_size(size);
            }
            window.window().set_maximized(maximized);
            wait = 5;
        }
        if wait > 0 {
            wait -= 1;
        } else {
            maximized = window.window().is_maximized();
            if !maximized && !window.window().is_minimized() {
                size = Some(window.window().size());
            }
        }
        window.set_page(window.get_page());
        window.set_tab(window.get_tab());
        window.set_chat(window.get_chat());
        window.set_adding(window.get_adding());
        window.set_selected(window.get_selected());
        window.set_theme(window.get_theme());
        let data = window.global::<Data>();
        data.set_claude(data.get_claude());
        data.set_codex(data.get_codex());
        data.set_show_auto(data.get_show_auto());
        data.set_complete(data.get_complete());
        data.set_closed(data.get_closed());
        data.set_behind(data.get_behind());
        data.set_late(data.get_late());
        data.set_closable(data.get_closable());
        data.set_year(data.get_year());
    });
    Some(timer)
}

fn main() -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
    let args: Vec<i32> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let arg = |i: usize, default| args.get(i).copied().unwrap_or(default);
    window.set_page(arg(0, 0));
    window.set_tab(arg(1, 0));
    window.set_chat(arg(2, 1) == 1);
    window.set_adding(arg(3, 0) == 1);
    window.set_selected(arg(4, -1));
    window.set_theme(arg(5, 0));

    accounts::fill(&window.global::<Data>());
    closing(&window);
    let mut state = State { orders: vec![], current: 0, next_id: 0, done: vec![] };
    let cards = card();
    // 変更と削除は、明細ではなく帳簿から見つけた分
    let from_file = cards.iter().flatten().filter(|d| d.kind == ADD && d.need != Need::Month).count();
    state.add("カード明細", "Claude  1/10 10:15", cards);
    state.add("ガス代 1〜12月", "Claude  1/10 10:32", gas());
    state.current = arg(6, 0) as usize;
    let bank_count = bank().iter().flatten().count();

    let data = window.global::<Data>();
    let file = |name: &str, count: usize, state| File {
        name: name.into(),
        size: format!("{count}件").into(),
        days: "1/5〜12/28".into(),
        state,
        account: -1,
        ..Default::default()
    };
    let paper = |name: &str, shop: &str, size: &str, days: &str| File {
        name: name.into(),
        note: shop.into(),
        size: size.into(),
        days: days.into(),
        account: -1,
        receipt: true,
        ..Default::default()
    };
    data.set_papers(ModelRc::new(VecModel::from(vec![
        paper("IMG_0412.jpg", "見本文具店 コピー用紙", "1,030円", "12/10"),
        paper("IMG_0413.jpg", "見本タクシー 乗車料金", "1,740円", "12/18"),
    ])));
    data.set_files(ModelRc::new(VecModel::from(vec![
        file("bank_2027.csv", bank_count, 0),
        file("card_2027.csv", from_file, 0),
        file("card_2027 (1).csv", from_file, 1),
    ])));
    data.set_can_sort(true);
    chat(&window, state.orders[1].id, state.orders[0].id);
    if arg(7, 1) != 1 {
        data.set_claude(false);
    }
    if arg(7, 1) == 0 {
        // AIを一度も使っていない人。下書きは、手で帳簿に入れたことにする
        state.done.extend(state.orders.drain(..).flat_map(|o| o.drafts).filter(|d| d.need != Need::Month));
        let files = data.get_files().iter().take(1).collect::<Vec<_>>();
        data.set_files(ModelRc::new(VecModel::from(files)));
        let chats = data.get_chats();
        chats.as_any().downcast_ref::<VecModel<Chat>>().expect("チャットの一覧").clear();
        data.invoke_new_chat();
        if arg(0, 0) == 0 {
            window.set_page(1);
        }
    }
    render(&window, &state, "");

    // 画面の操作で中身を変え、描き直す
    let state = Rc::new(RefCell::new(state));
    let act = {
        let (window, state) = (window.as_weak(), state.clone());
        move |change: &dyn Fn(&mut State) -> String| {
            let mut state = state.borrow_mut();
            let notice = change(&mut state);
            state.tidy();
            render(&window.unwrap(), &state, &notice);
        }
    };
    let f = act.clone();
    data.on_show(move |i| {
        f(&|s| {
            s.current = i as usize;
            String::new()
        });
    });
    let f = act.clone();
    data.on_toggle(move |id| {
        f(&|s| {
            s.find(id).checked ^= true;
            String::new()
        });
    });
    let f = act.clone();
    data.on_check_all(move |group, on| {
        f(&|s| {
            // まとめて選ぶときは、削除を含めない
            let hit = |g| if group == 0 { g == ADD || g == CHANGE } else { g == group as usize };
            s.drafts().iter_mut().filter(|d| hit(d.group())).for_each(|d| d.checked = on);
            String::new()
        });
    });
    let f = act.clone();
    data.on_check_bundle(move |id, on| {
        f(&|s| {
            let row = s.row(id);
            s.drafts().iter_mut().filter(|d| row.contains(&d.id)).for_each(|d| d.checked = on);
            String::new()
        });
    });
    let f = act.clone();
    data.on_reject(move |id| {
        f(&|s| {
            s.drafts().retain(|d| d.id != id);
            "1件を外しました".into()
        });
    });
    let f = act.clone();
    data.on_reject_bundle(move |id| {
        f(&|s| {
            let row = s.row(id);
            s.drafts().retain(|d| !row.contains(&d.id));
            format!("{}件を却下しました", row.len())
        });
    });
    let choose = |s: &mut State, ids: &[i32], name: &str| {
        match name {
            "科目を選ぶ" => return String::new(),
            "事業と関係ない" => s.drafts().retain(|d| !ids.contains(&d.id)),
            _ => s.drafts().iter_mut().filter(|d| ids.contains(&d.id)).for_each(|d| d.choose(name)),
        }
        format!("{}件を「{name}」にしました", ids.len())
    };
    let f = act.clone();
    data.on_choose_account(move |id, name| f(&|s| choose(s, &[id], &name)));
    let f = act.clone();
    data.on_choose_bundle(move |id, name| {
        f(&|s| {
            let row = s.row(id);
            choose(s, &row, &name)
        });
    });
    let f = act.clone();
    data.on_settle(move |id| {
        f(&|s| {
            s.find(id).settle();
            "確認済みにしました".into()
        });
    });
    let f = act.clone();
    data.on_fill(move |id, text| {
        f(&|s| {
            let Some(amount) = parse(&text) else {
                return "金額は1円以上の数字で入れてください".into();
            };
            let d = s.find(id);
            d.split.legs().for_each(|l| l.1 = amount);
            d.settle();
            "追加に移しました".into()
        });
    });
    let f = act.clone();
    data.on_approve(move || {
        f(&|s| {
            let picked = |d: &Draft| d.need == Need::None && d.checked;
            let (done, rest): (Vec<_>, Vec<_>) = s.drafts().drain(..).partition(picked);
            *s.drafts() = rest;
            let count = done.len();
            s.done.extend(done);
            format!("{count}件を帳簿に入れました")
        });
    });

    let (weak, st) = (window.as_weak(), state.clone());
    data.on_edit(move |id| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let mut state = st.borrow_mut();
        let siblings = state.row(id).len() - 1;
        let d = state.find(id);
        data.set_form(DraftForm { date: d.card().date, summary: d.name.as_str().into(), reason: "".into() });
        show_split(&data, &d.split);
        data.set_siblings(siblings as i32);
        data.set_form_error("".into());
        data.set_editing(id);
    });
    let (weak, f) = (window.as_weak(), act.clone());
    data.on_save(move |together| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let form = data.get_form();
        let Some((month, day)) = month_day(&form.date) else {
            data.set_form_error("日付は 7/31 の形で".into());
            return;
        };
        let split = match read_split(&data) {
            Ok(split) => split,
            Err(e) => {
                data.set_form_error(e.into());
                return;
            }
        };
        let id = data.get_editing();
        data.set_editing(-1);
        f(&|s| {
            let ids = if together { s.row(id) } else { vec![id] };
            for d in s.drafts().iter_mut().filter(|d| ids.contains(&d.id)) {
                // ほかの件は、金額はそのままで科目だけそろえる
                d.split = if d.id == id { split.clone() } else { Split::new(&split.line(), d.split.total()) };
                if d.need == Need::Account && !d.split.unknown() {
                    d.settle();
                }
            }
            let d = s.find(id);
            (d.date, d.name) = (format!("{month:02}-{day:02}"), form.summary.to_string());
            format!("{}件を直しました", ids.len())
        });
    });

    presentation::split::wire(&window);
    let (named, used) = (act.clone(), state.clone());
    accounts::wire(
        &window,
        // 承認待ちの科目は名前で持っているので、一緒に直す
        move |old, new| {
            named(&|s| {
                s.orders.iter_mut().flat_map(|o| &mut o.drafts).for_each(|d| d.rename(old, new));
                String::new()
            });
        },
        move |name| used.borrow().orders.iter().flat_map(|o| &o.drafts).any(|d| d.uses(name)),
    );
    let turn = journal(&window, arg(4, -1));
    // 年を切り替える。承認待ち、ミスチェック、明細も、その年のものにする
    let rest = RefCell::new((
        State { orders: vec![], current: 0, next_id: 0, done: vec![] },
        years::rules(),
        ModelRc::default(),
        false,
        ModelRc::default(),
        ModelRc::default(),
    ));
    let (weak, st) = (window.as_weak(), state.clone());
    data.on_switch_year(move |year| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        if data.get_year() == year {
            return;
        }
        window.set_selected(-1);
        window.set_adding(false);
        let mut state = st.borrow_mut();
        let mut rest = rest.borrow_mut();
        std::mem::swap(&mut *state, &mut rest.0);
        let (rules, files, sort) = (data.get_rules(), data.get_files(), data.get_can_sort());
        data.set_rules(std::mem::replace(&mut rest.1, rules));
        data.set_files(std::mem::replace(&mut rest.2, files));
        data.set_can_sort(std::mem::replace(&mut rest.3, sort));
        // 見本の表記ゆれと二重登録は、2027年の分
        let (typos, doubles) = (data.get_typos(), data.get_doubles());
        data.set_typos(std::mem::replace(&mut rest.4, typos));
        data.set_doubles(std::mem::replace(&mut rest.5, doubles));
        turn(year);
        data.invoke_turned();
        render(&window, &state, "");
    });

    let f = act.clone();
    let weak = window.as_weak();
    data.on_open_set(move |set| {
        // 見本の依頼は、どれも2027年の分
        weak.unwrap().global::<Data>().invoke_switch_year(2027);
        f(&|s| {
            s.current = s.orders.iter().position(|o| set == o.id).unwrap_or(s.current);
            String::new()
        });
    });
    let f = act.clone();
    data.on_rename(move |i, title| {
        f(&|s| {
            s.orders[i as usize].title = title.trim().into();
            String::new()
        });
    });
    let (fix, jump) = (act.clone(), act.clone());
    let (weak, f) = (window.as_weak(), act);
    data.on_sort_files(move || {
        weak.unwrap().global::<Data>().set_sorting(true);
        let (weak, f) = (weak.clone(), f.clone());
        Timer::single_shot(Duration::from_millis(1500), move || {
            let window = weak.unwrap();
            let data = window.global::<Data>();
            data.set_sorting(false);
            data.set_can_sort(false);
            let mut first = data.get_files().row_data(0).unwrap();
            first.state = 1;
            data.get_files().set_row_data(0, first);
            f(&|s| {
                s.add("銀行明細", "Claude  1/10 11:04", bank());
                s.current = s.orders.len() - 1;
                String::new()
            });
            window.set_page(0);
        });
    });
    let clear = {
        let (weak, f) = (window.as_weak(), fix);
        // 「抜けている」のカードがあれば、それを片付ける
        move |row: i32, month: usize, new: Option<i64>| {
            let rule = weak.unwrap().global::<Data>().get_rules().row_data(row as usize).unwrap();
            f(&|s| {
                for o in &mut s.orders {
                    o.drafts.retain(|d| d.need != Need::Month || !d.is(&rule.name, month));
                }
                // 本人が入れた金額なので、承認を待たずに帳簿へ入れる
                if let Some(amount) = new {
                    let mut draft = spread(&rule.name, &rule.accounts, "", 1, 28, amount, 0);
                    draft[0].date = format!("{:02}-28", month + 1);
                    s.done.append(&mut draft);
                }
                String::new()
            });
            rule
        }
    };
    let clear = Rc::new(clear);
    let (weak, f) = (window.as_weak(), clear.clone());
    let going = Rc::new(std::cell::Cell::new((0, 0)));
    let (go, w) = (going.clone(), weak.clone());
    data.on_enter_month(move |row, month| {
        go.set((row, month));
        let window = w.unwrap();
        let data = window.global::<Data>();
        let rule = data.get_rules().row_data(row as usize).unwrap();
        let amount = if rule.steady { parse(&rule.amount).unwrap_or(0) } else { 0 };
        show_split(&data, &Split::new(&rule.accounts, amount));
        data.set_entry(Entry {
            date: rule.dates.row_data(month as usize).unwrap(),
            summary: format!("{} {}月分", rule.name, month + 1).into(),
            ..Default::default()
        });
        data.set_entry_error("".into());
        data.set_entry_notice("".into());
        data.set_amount_first(true);
        data.set_dirty(true);
    });
    data.on_month_entered(move || {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let (row, month) = going.get();
        remember(&data);
        let rule = f(row, month as usize, Some(1));
        rule.months.set_row_data(month as usize, 1);
        data.set_entry_notice("".into());
        told(&data, format!("「{}」の{}月分を帳簿に入れました", rule.name, month + 1));
        ENTERED.set(data.get_entries().iter().map(|e| e.no).max());
    });
    let (weak, f) = (window.as_weak(), clear);
    mistakes(&window);
    data.on_skip_month(move |row, month| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        remember(&data);
        let rule = f(row, month as usize, None);
        rule.months.set_row_data(month as usize, 5);
        told(&data, format!("「{}」の{}月は、なしにしました", rule.name, month + 1));
    });
    // 行ごと除外済みに移す
    let weak = window.as_weak();
    data.on_hide_rule(move |row| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        remember(&data);
        let rule = data.get_rules().row_data(row as usize).unwrap();
        HIDDEN.with_borrow_mut(|h| {
            h.retain(|r| r.name != rule.name);
            h.push(rule.clone());
        });
        data.set_rules(without(&data.get_rules(), row));
        let added = kept(2, rule.name.to_string(), &rule.accounts);
        let all: Vec<_> = data.get_kept().iter().filter(|k| k.name != rule.name).chain([added]).collect();
        data.set_kept(ModelRc::new(VecModel::from(all)));
        told(&data, format!("「{}」は、もう出しません", rule.name));
    });
    let weak = window.as_weak();
    data.on_resume_month(move |row, month| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        remember(&data);
        let rule = data.get_rules().row_data(row as usize).unwrap();
        rule.months.set_row_data(month as usize, 3);
        told(&data, format!("「{}」の{}月を、抜けに戻しました", rule.name, month + 1));
    });
    // 今は6月の終わり。7月から後は、まだ来ていない
    data.set_begun_months(6);
    let half = [
        ("水道代", [4, 1, 4, 3, 4, 1]),
        ("国民年金", [1, 1, 3, 1, 5, 1]),
        ("税理士", [1, 1, 1, 1, 3, 1]),
        ("動画編集ソフト", [1, 1, 1, 3, 3, 3]),
        ("Suicaチャージ", [1, 1, 3, 1, 3, 1]),
        ("みなと企画 振込", [1, 1, 1, 3, 1, 1]),
    ];
    let cut = |rule: &Rule| {
        let known = half.iter().find(|(name, _)| rule.name == *name);
        for m in 0..12 {
            let now = if m >= 6 { 4 } else { known.map_or_else(|| rule.months.row_data(m).unwrap(), |(_, r)| r[m]) };
            rule.months.set_row_data(m, now);
        }
    };
    // 本物と同じく、抜けのあるものを上に並べる
    let mut sorted: Vec<_> = data.get_rules().iter().collect();
    let more = |name: &str, accounts: &str, amount: &str, months: [i32; 12]| Rule {
        name: name.into(),
        accounts: accounts.into(),
        amount: amount.into(),
        months: ModelRc::new(VecModel::from_iter(months)),
        ..Default::default()
    };
    // 見張らなくてよさそうなもの
    sorted.insert(0, more("Suicaチャージ", "旅費交通費 / 現金", "3,000", [1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 1, 1]));
    sorted.insert(1, more("みなと企画 振込", "普通預金 / 売上", "55,000", [1, 1, 1, 1, 3, 1, 1, 1, 1, 3, 1, 1]));
    sorted.iter().for_each(cut);
    sorted.sort_by_key(|r| !r.months.iter().any(|m| m == 3));
    data.set_rules(ModelRc::new(VecModel::from(sorted)));
    count_missing(&data);
    let first: Vec<_> = data.get_rules().iter().map(|r| r.name).collect();
    for (i, name) in first.iter().enumerate() {
        let rules = data.get_rules();
        let dates = ModelRc::new(VecModel::from_iter((1..=12).map(|m| format!("{m}/28").into())));
        let steady = !["電気代", "ガス代", "水道代", "Suicaチャージ", "みなと企画 振込"].contains(&name.as_str());
        rules.set_row_data(i, Rule { dates, steady, ..rules.row_data(i).unwrap() });
    }
    let (weak, f) = (window.as_weak(), jump);
    data.on_open_draft(move |row, month| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let rule = data.get_rules().row_data(row as usize).unwrap();
        f(&|s| {
            let hit = |d: &Draft| d.need != Need::Month && d.is(&rule.name, month as usize);
            if let Some(i) = s.orders.iter().position(|o| o.drafts.iter().any(hit)) {
                s.current = i;
                data.set_focus(s.drafts().iter().find(|d| hit(d)).unwrap().id);
            }
            String::new()
        });
        window.set_page(0);
    });
    // 損益計算書だけ変えた見本。1=仕入れも家族への給料もない 2=さらに赤字
    let figure = |name: &str, amount: i64| Figure {
        name: name.into(),
        amount: yen(amount).into(),
        value: amount as f32,
        ..Default::default()
    };
    let plain = arg(8, 0);
    if plain > 0 {
        data.set_uses_stock(false);
        data.set_goods(Figure::default());
        data.set_goods_parts(ModelRc::default());
        data.set_family(Figure::default());
        data.set_gain(figure("利益", if plain == 2 { -127_700 } else { 2_072_300 }));
    }
    if plain == 2 {
        data.set_sales(figure("売上", 200_000));
    }

    if arg(9, 0) == 1 {
        data.invoke_switch_year(2028);
    }

    let _keep = keep_screen(&window);
    window.run()
}

/// 締められるのは2027年だけ
fn closing(window: &AppWindow) {
    let data = window.global::<Data>();
    data.set_complete(true);
    // 締めたかどうかを画面に出す
    let show = |data: &Data, done: bool| {
        let last = data.get_year() == 2027;
        data.set_closed(last && done);
        data.set_closable(last && !done);
        data.set_behind(if last || done { 0 } else { 2027 });
        data.set_late(true);
    };
    show(&data, false);
    let done = Rc::new(std::cell::Cell::new(false));
    let on = |set: Option<bool>| {
        let (weak, done) = (window.as_weak(), done.clone());
        move || {
            done.set(set.unwrap_or(done.get()));
            show(&weak.unwrap().global::<Data>(), done.get());
        }
    };
    let (close, open, turned) = (on(Some(true)), on(Some(false)), on(None));
    data.on_close_year(move |_| close());
    data.on_ask_reopen(open);
    let weak = window.as_weak();
    let print = weak.clone();
    data.on_ask_print(move || print.unwrap().global::<Data>().set_printing(true));
    data.on_ask_close(move |year| weak.unwrap().global::<Data>().set_closing(year));
    data.on_turned(turned);

    let find = |name: &str| data.get_accounts().iter().position(|a| a.name == name).map_or(-1, |i| i as i32);
    let leg = |name: &str, amount: &str| Leg { account: find(name), amount: amount.into() };
    data.set_openings(ModelRc::new(VecModel::from(vec![
        leg("普通預金", "500,000"),
        leg("車両運搬具", "200,000"),
        leg("未払金", "30,000"),
    ])));
    data.set_opening_year(2026);
    data.set_opening_capital("670,000円".into());
    let ratio = |name: &str| Ratio { account: find(name), percent: "35".into() };
    data.set_ratios(ModelRc::new(VecModel::from(vec![ratio("地代家賃"), ratio("水道光熱費")])));
}

thread_local! {
    /// チャットの中身。並びは data.chats と同じ
    static CHATS: Rc<RefCell<Vec<Rc<VecModel<Message>>>>> = Rc::default();
}

/// 決まった返事を、少しずつ出す
fn chat(window: &AppWindow, gas: i32, card: i32) {
    let data = window.global::<Data>();
    let me = |text: &str| Message { kind: 0, text: text.into(), ..Default::default() };
    let answer = |text: &str| Message { kind: 1, text: text.into(), ..Default::default() };
    let step =
        |text: &str, detail: &str| Message { kind: 2, text: text.into(), detail: detail.into(), ..Default::default() };
    let link = |set: i32| Message { kind: 3, set, ..Default::default() };
    let logs = [
        vec![
            me("1〜12月のガス代を入れて"),
            step("明細を検索", "「ガス」 2027年  12件"),
            step("過去の仕訳を確認", "去年は水道光熱費 / 普通預金"),
            step("下書きを作成", "12件  58,820円"),
            answer("1〜12月のガス代を、12件の下書きにしました。科目は去年と同じ水道光熱費です。"),
            link(gas),
        ],
        vec![
            me("カード明細を仕分けて"),
            step("明細を読む", "card_2027.csv  84件"),
            step("過去の仕訳を確認", "同じ店の科目を調べる"),
            step("下書きを作成", "92件"),
            answer("カード明細を下書きにしました。科目が分からないものなど、10件は確認してください。"),
            link(card),
        ],
        vec![
            me("今年の経費はいくら?"),
            step("帳簿を集計", "2027年の経費"),
            answer("327,700円です。一番多いのは地代家賃の168,000円です。"),
        ],
    ];
    let chat = |title: &str, day: &str| Chat { title: title.into(), day: day.into(), ..Default::default() };
    let chats = Rc::new(VecModel::from(vec![
        chat("1〜12月のガス代", "1/10"),
        chat("カード明細の仕分け", "1/10"),
        chat("今年の経費", "1/8"),
    ]));
    let saved = logs.map(|l| Rc::new(VecModel::from(l))).to_vec();
    let logs = CHATS.with(Rc::clone);
    *logs.borrow_mut() = saved;
    data.set_chats(chats.clone().into());
    let (weak, l) = (window.as_weak(), logs.clone());
    data.on_open_chat(move |i| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        data.invoke_stop();
        data.set_chat(i);
        data.set_messages(l.borrow()[i as usize].clone().into());
        data.set_chat_title(data.get_chats().row_data(i as usize).unwrap().title);
        data.set_listing(false);
    });
    let timer = Rc::new(Timer::default());

    let (weak, t) = (window.as_weak(), timer.clone());
    data.on_send(move |text| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        // 最初に送ったときに、履歴に載せる
        if data.get_chat() < 0 {
            chats.insert(0, chat(&text, "1/10"));
            logs.borrow_mut().insert(0, Rc::new(VecModel::default()));
            data.invoke_open_chat(0);
        }
        data.set_listing(false);
        let rows = logs.borrow()[data.get_chat() as usize].clone();
        rows.push(Message { kind: 0, text, ..Default::default() });
        data.set_working(true);
        let answer: Vec<char> = "これはモックなので、決まった返事だけを出しています。本物では、ここにAIが調べた結果が出て、下書きができると確認するボタンが付きます。".chars().collect();
        let (weak, rows, tick) = (weak.clone(), rows.clone(), RefCell::new(0usize));
        t.start(slint::TimerMode::Repeated, Duration::from_millis(40), move || {
            *tick.borrow_mut() += 1;
            let step = |text: &str, detail: &str| rows.push(Message { kind: 2, text: text.into(), detail: detail.into(), ..Default::default() });
            match *tick.borrow() {
                20 => step("明細を検索", "見本の動き"),
                45 => step("過去の仕訳を確認", "見本の動き"),
                70 => rows.push(Message { kind: 1, ..Default::default() }),
                n if n > 70 => {
                    let shown = ((n - 70) * 2).min(answer.len());
                    let text: String = answer[..shown].iter().collect();
                    rows.set_row_data(rows.row_count() - 1, Message { kind: 1, text: text.into(), ..Default::default() });
                    if shown == answer.len() {
                        weak.unwrap().global::<Data>().invoke_stop();
                    }
                }
                _ => {}
            }
        });
    });
    let (weak, t) = (window.as_weak(), timer);
    data.on_stop(move || {
        t.stop();
        weak.unwrap().global::<Data>().set_working(false);
    });
    let weak = window.as_weak();
    data.on_new_chat(move || {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        data.invoke_stop();
        data.set_chat(-1);
        data.set_chat_title("".into());
        data.set_messages(ModelRc::default());
        data.set_listing(false);
    });
    let weak = window.as_weak();
    data.on_rename_chat(move |title| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let (chats, i) = (data.get_chats(), data.get_chat() as usize);
        chats.set_row_data(i, Chat { title: title.clone(), ..chats.row_data(i).unwrap() });
        data.set_chat_title(title);
    });
    // まだのAIを1つ見つけたことにする
    let weak = window.as_weak();
    data.on_find_ai(move || {
        weak.unwrap().global::<Data>().set_finding(true);
        let weak = weak.clone();
        Timer::single_shot(Duration::from_secs(1), move || {
            let window = weak.unwrap();
            let data = window.global::<Data>();
            if data.get_claude() {
                data.set_codex(true)
            } else {
                data.set_claude(true)
            }
            data.set_finding(false);
        });
    });
    data.invoke_open_chat(0);
}

fn render(window: &AppWindow, state: &State, notice: &str) {
    let data = window.global::<Data>();
    let asking = |o: &Order| o.drafts.iter().filter(|d| d.need != Need::None).count() as i32;
    let request = |o: &Order| Request {
        title: o.title.as_str().into(),
        made: o.made.into(),
        count: o.drafts.len() as i32,
        asking: asking(o),
    };
    // 数が同じなら作り直さない
    if data.get_requests().row_count() == state.orders.len() {
        update(&data.get_requests(), state.orders.iter().map(request));
    } else {
        data.set_requests(ModelRc::new(VecModel::from_iter(state.orders.iter().map(request))));
    }
    data.set_request(state.current as i32);
    data.set_waiting(state.orders.iter().map(|o| o.drafts.len() as i32).sum());
    let drafts = state.orders.get(state.current).map_or(&[][..], |o| &o.drafts);
    let groups = [REVIEW, ADD, CHANGE, DELETE].map(|g| group(drafts.iter().filter(|d| d.group() == g)));
    data.set_all_checked(
        groups[ADD].count + groups[CHANGE].count > 0 && groups[ADD].all_checked && groups[CHANGE].all_checked,
    );
    data.set_picked(drafts.iter().filter(|d| d.need == Need::None && d.checked).count() as i32);
    data.set_notice(notice.into());

    // 見本のチャットと、締めるときに知らせる残りの件数は、2027年の分
    let last = data.get_year() == 2027;
    if last {
        data.set_last_waiting(data.get_waiting());
    }
    if last {
        show_waiting(&data, state);
    }

    // ミスチェックの「承認待ち」「抜け」「済」を、下書きの今の状態に合わせる
    for rule in data.get_rules().iter() {
        for m in 0..rule.months.row_count() {
            let waiting =
                state.orders.iter().flat_map(|o| &o.drafts).any(|d| d.need != Need::Month && d.is(&rule.name, m));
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
    count_missing(&data);

    presentation::review::put_groups(&data, groups.to_vec());
}

/// チャットに出す、作った下書きの残り
fn show_waiting(data: &Data, state: &State) {
    let logs = CHATS.with(Rc::clone);
    for (i, rows) in logs.borrow().iter().enumerate() {
        for (n, mut m) in rows.iter().enumerate().filter(|(_, m)| m.kind == 3) {
            let order = state.orders.iter().find(|o| m.set == o.id);
            m.waiting = order.map_or(0, |o| o.drafts.len() as i32);
            m.text = order.map_or(m.text, |o| o.title.as_str().into());
            if let Some(mut c) = data.get_chats().row_data(i) {
                c.waiting = m.waiting;
                put(&data.get_chats(), i, c);
            }
            put(&rows.clone().into(), n, m);
        }
    }
}

fn count_missing(data: &Data) {
    let kinds: Vec<_> = data.get_kept().iter().map(|k| k.kind).collect();
    let count = |kind| kinds.iter().filter(|k| **k == kind).count() as i32;
    data.set_kept_counts(ModelRc::new(VecModel::from_iter((0..3).map(count))));
    let count = data.get_rules().iter().filter(|r| r.months.iter().any(|m| m == 3)).count();
    data.set_missing(count as i32);
    if data.get_year() == 2027 {
        data.set_last_missing(count as i32);
    }
}

fn update<T: Clone + PartialEq + 'static>(model: &ModelRc<T>, rows: impl Iterator<Item = T>) {
    rows.enumerate().for_each(|(i, row)| put(model, i, row));
}

fn put<T: Clone + PartialEq + 'static>(model: &ModelRc<T>, i: usize, row: T) {
    if model.row_data(i).as_ref() != Some(&row) {
        model.set_row_data(i, row);
    }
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
        let total = r.iter().map(|d| d.split.total()).sum();
        Bundle {
            first: r[0].id,
            name: r[0].name.as_str().into(),
            count: r.len() as i32,
            total: if total == 0 { "".into() } else { format!("合計 {}円", yen(total)).into() },
            reason: r[0].reason.into(),
            need: r[0].need as i32,
            lines: r.iter().map(|d| d.split.extra_lines()).max().unwrap_or(0),
            all_checked: r.iter().all(|d| d.checked),
            cards: ModelRc::new(VecModel::from_iter(r.iter().map(|d| d.card()))),
        }
    };
    let bundles: Vec<_> = rows.iter_mut().map(bundle).collect();
    Group {
        count: bundles.iter().map(|b| b.count).sum(),
        twins: bundles.iter().filter(|b| b.need == Need::Duplicate as i32).map(|b| b.count).sum(),
        privates: 0,
        all_checked: bundles.iter().all(|b| b.all_checked),
        bundles: ModelRc::new(VecModel::from(bundles)),
    }
}

/// 総勘定元帳。最初の残高は、決算書の金額から一覧にある仕訳の分を戻して決める
fn ledger(
    data: &Data,
    entries: Rc<VecModel<Entry>>,
    year: &Year,
    first: Posting,
) -> Box<dyn Fn(i32) -> ModelRc<Posting>> {
    let shares = year.shares.clone();
    let human = year.human.borrow().clone();
    // 自動の行は、一覧に出していなくても元帳には載せる
    let at_first = || shares.iter().chain(&human);
    let shares = year.shares.clone();
    let entered = move || shares.clone().into_iter().chain(entries.iter().filter(|e| e.auto == 0).collect::<Vec<_>>());
    let accounts = data.get_accounts();
    let find = |name: &str| accounts.iter().position(|a| a.kind >= 0 && a.name == name);
    // 借方の合計から貸方の合計を引いた額
    let total =
        |legs: &ModelRc<Leg>, id| legs.iter().filter(|l| l.account == id).filter_map(|l| parse(&l.amount)).sum::<i64>();
    let debit_side = |kind| kind == 1 || kind == 2; // 費用と資産は、借方で増える
    let mut before = std::collections::HashMap::new();
    for (name, amount) in year.books.amounts() {
        let (Some(at), Some(amount)) = (find(&name), parse(&amount)) else { continue };
        let id = at as i32;
        let moved: i64 = at_first().map(|e| total(&e.debits, id) - total(&e.credits, id)).sum();
        let sign = if debit_side(accounts.row_data(at).expect("科目").kind) { 1 } else { -1 };
        before.insert(id, amount - sign * moved);
    }

    Box::new(move |id| {
        let Some(account) = accounts.row_data(id as usize) else { return ModelRc::default() };
        let sign = if debit_side(account.kind) { 1 } else { -1 };
        let mut balance = before.get(&id).copied().unwrap_or(0);
        let show = |n: i64| if n == 0 { String::new() } else { yen(n) };
        let mut rows = vec![];
        if balance != 0 {
            rows.push(Posting { balance: yen(balance).into(), ..first.clone() });
        }
        let list: Vec<Entry> = entered().collect();
        for e in list.iter().rev() {
            let (debit, credit) = (total(&e.debits, id), total(&e.credits, id));
            if debit == 0 && credit == 0 {
                continue;
            }
            balance += sign * (debit - credit);
            let others = if debit > 0 { &e.credits } else { &e.debits };
            let first = others.row_data(0).and_then(|l| accounts.row_data(l.account as usize)).unwrap_or_default().name;
            let more = if others.row_count() > 1 { "ほか" } else { "" };
            rows.push(Posting {
                no: e.no,
                date: e.date.clone(),
                summary: e.summary.clone(),
                other: format!("{first}{more}").into(),
                debit: show(debit).into(),
                credit: show(credit).into(),
                balance: yen(balance).into(),
            });
        }
        ModelRc::new(VecModel::from(rows))
    })
}

/// 1年分の帳簿
struct Year {
    /// 人が入れた仕訳。開いていない間だけ、ここに置く
    human: RefCell<Vec<Entry>>,
    shares: Vec<Entry>,
    opening: Entry,
    books: Books,
}

/// 仕訳の画面の、保存と削除。年を切り替える手続きを返す
fn journal(window: &AppWindow, selected: i32) -> impl Fn(i32) + use<> {
    let data = window.global::<Data>();
    let version = |title: String, made: &str, detail: String| Version {
        title: title.into(),
        made: made.into(),
        detail: detail.into(),
    };
    let fill = |e: &mut Entry, data: &Data, split: &Split| {
        (e.debits, e.credits) = (legs(data, &split.debits), legs(data, &split.credits));
        e.accounts = split.line().into();
        e.amount = yen(split.total()).into();
    };
    let sample = |&(no, date, summary, partner, accounts, amount, by): &(i32, &str, &str, &str, &str, i64, &str)| {
        let made = if by == "本人" { "本人が入力" } else { "下書きを本人が承認" };
        let first = version("1版 作成".into(), &format!("{date} 21:04  {made}"), String::new());
        let mut e = Entry {
            no,
            date: date.into(),
            summary: summary.into(),
            partner: partner.into(),
            by: by.into(),
            history: ModelRc::new(VecModel::from(vec![first])),
            ..Default::default()
        };
        fill(&mut e, &data, &Split::new(accounts, amount));
        e
    };
    let entries = Rc::new(VecModel::from_iter(
        [
            (51, "6/30", "生活費", "", "事業主貸 / 普通預金", 200_000, "本人"),
            (
                50,
                "6/30",
                "デザイン 6月分",
                "つきみデザイン",
                "外注工賃 50000 + 支払手数料 440 / 普通預金",
                50_440,
                "AI",
            ),
            (49, "6/27", "家賃 6月分", "みどり不動産", "地代家賃 / 普通預金", 80_000, "AI"),
            (48, "6/25", "売上 5月分", "あおば商事", "普通預金 359160 + 事業主貸 40840 / 売上", 400_000, "本人"),
            (47, "6/20", "携帯電話 6月分", "", "通信費 / 未払金", 4980, "AI"),
            (52, "6/15", "カード引き落とし", "", "未払金 / 普通預金", 25_000, "AI"),
            (46, "6/13", "電気代 6月分", "", "水道光熱費 / 普通預金", 5200, "AI"),
            (45, "6/10", "SUICA", "", "旅費交通費 / 未払金", 5000, "AI"),
            (44, "6/10", "SUICA", "", "旅費交通費 / 未払金", 5000, "本人"),
            (43, "6/9", "プリンターのインク", "", "消耗品費 / 未払金", 3480, "AI"),
            (42, "6/8", "駐車場", "", "旅費交通費 / 未払金", 3000, "本人"),
        ]
        .iter()
        .map(sample),
    ));
    // 自動の行。普段は一覧に出さない
    let auto = |no, date: &str, summary: &str, note: &str, kind, accounts: &str, amount| {
        let mut e = Entry {
            no,
            date: date.into(),
            summary: summary.into(),
            partner: note.into(),
            auto: kind,
            ..Default::default()
        };
        fill(&mut e, &data, &Split::new(accounts, amount));
        e
    };
    let shares = [
        auto(-1, "12/31", "地代家賃の私用分", "480,000円の65%", 1, "事業主貸 / 地代家賃", 312_000),
        auto(-2, "12/31", "水道光熱費の私用分", "62,000円の65%", 1, "事業主貸 / 水道光熱費", 40_300),
    ];
    let opening = auto(
        -3,
        "1/1",
        "前の年からの繰り越し",
        "",
        2,
        "普通預金 500000 + 商品 100000 + 車両運搬具 200000 / 未払金 30000 + 元入金 770000",
        0,
    );
    let share = |no, name: &str, all: i64| {
        auto(
            no,
            "12/31",
            &format!("{name}の私用分"),
            &format!("{}円の65%", yen(all)),
            1,
            &format!("事業主貸 / {name}"),
            all * 65 / 100,
        )
    };
    let next = {
        let shares = vec![share(-1, "地代家賃", 160_000), share(-2, "水道光熱費", 19_500)];
        let opening = auto(-3, "1/1", "前の年からの繰り越し", "", 2, years::OPENING, 0);
        let human: Vec<_> = years::ENTRIES.iter().map(sample).collect();
        let all: Vec<_> = human.iter().chain(&shares).cloned().collect();
        Year { books: Books::sum(&data, &opening, &all), human: RefCell::new(human), shares, opening }
    };
    let this = Year {
        human: RefCell::new(entries.iter().collect()),
        shares: shares.to_vec(),
        opening,
        books: Books::read(&data),
    };
    data.set_entries(entries.clone().into());
    let ledgers = [
        ledger(&data, entries.clone(), &this, Posting { summary: "5月までの残高".into(), ..Default::default() }),
        ledger(
            &data,
            entries.clone(),
            &next,
            Posting {
                no: -3, date: "1/1".into(), summary: "前の年からの繰り越し".into(), ..Default::default()
            },
        ),
    ];
    let weak = window.as_weak();
    data.on_posting_months(|_| ModelRc::from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]));
    data.on_postings(move |id, _| ledgers[(weak.unwrap().global::<Data>().get_year() - 2027) as usize](id));
    let accounts = data.get_accounts();
    data.on_find_account(move |name| {
        accounts.iter().position(|a| a.kind >= 0 && a.name == name).map_or(-1, |i| i as i32)
    });
    let years = Rc::new([this, next]);
    let (weak, list, all) = (window.as_weak(), entries.clone(), years.clone());
    data.on_switch_auto(move |on| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let year = &all[(data.get_year() - 2027) as usize];
        let human: Vec<Entry> = list.iter().filter(|e| e.auto == 0).collect();
        // 年末の分はまとめてたたみ、年始の1行はいつも出す
        let head = Entry {
            no: i32::MIN,
            date: "12/31".into(),
            summary: format!("自動の仕訳 {}件", year.shares.len()).into(),
            auto: 5,
            ..Default::default()
        };
        let first = if on { &year.shares[..] } else { &[] };
        let rows = [head].into_iter().chain(first.iter().cloned()).chain(human).chain([year.opening.clone()]);
        list.set_vec(rows.collect::<Vec<_>>());
        data.set_show_auto(on);
    });
    data.invoke_switch_auto(false);
    let (weak, list) = (window.as_weak(), entries.clone());
    let turn = move |year: i32| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        *years[(data.get_year() - 2027) as usize].human.borrow_mut() = list.iter().filter(|e| e.auto == 0).collect();
        data.set_year(year);
        let now = &years[(year - 2027) as usize];
        list.set_vec(now.human.borrow().clone());
        now.books.show(&data);
        data.set_can_undo(false);
        data.set_entry_notice("".into());
        data.invoke_switch_auto(data.get_show_auto());
    };

    let weak = window.as_weak();
    let list = entries.clone();
    let find = window.as_weak();
    data.on_find_entry(move |no| {
        // 自動の行は、出してから探す
        if no < 0 {
            find.unwrap().global::<Data>().invoke_switch_auto(true);
        }
        list.iter().position(|e| e.no == no).map_or(-1, |i| i as i32)
    });
    data.on_open_entry(move |e| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        // 一覧の中身を書き換えないように、写しを直してもらう
        let copy = |legs: &ModelRc<Leg>| ModelRc::new(VecModel::from_iter(legs.iter()));
        if e.no == 0 {
            show_split(&data, &Split::new("地代家賃 / 普通預金", 0));
        } else {
            data.set_debits(copy(&e.debits));
            data.set_credits(copy(&e.credits));
            data.set_gap("".into());
        }
        data.set_entry(e);
        data.set_entry_error("".into());
        data.set_entry_notice("".into());
        data.set_dirty(false);
        data.set_amount_first(false);
    });
    data.invoke_open_entry(entries.row_data(selected as usize).unwrap_or_default());
    let weak = window.as_weak();
    data.on_copy_entry(move || {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        data.set_entry(Entry { no: 0, history: ModelRc::default(), ..data.get_entry() });
        data.set_entry_error("".into());
        data.set_dirty(true);
    });

    // 日付の新しい順に入れる
    let insert = |entries: &VecModel<Entry>, e: Entry| {
        let at = entries.iter().position(|o| month_day(&o.date) <= month_day(&e.date));
        entries.insert(at.unwrap_or(entries.row_count()), e);
    };
    let (weak, list) = (window.as_weak(), entries.clone());
    data.on_save_entry(move |index| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let mut e = data.get_entry();
        let split = read_split(&data).and_then(|split| {
            if month_day(&e.date).is_none() {
                Err("日付は 7/31 の形で")
            } else if e.summary.trim().is_empty() {
                Err("摘要を入れてください")
            } else if split.unknown() {
                Err("科目を選んでください")
            } else {
                Ok(split)
            }
        });
        data.set_entry_error(split.as_ref().err().copied().unwrap_or_default().into());
        let Ok(split) = split else { return false };
        fill(&mut e, &data, &split);
        let detail = |e: &Entry| format!("{}  {}円", e.accounts, e.amount);
        let mut stay = false;
        let mut history: Vec<_> = e.history.iter().collect();
        let notice = if index < 0 {
            e.no = list.iter().map(|o| o.no).max().unwrap_or(0) + 1;
            e.by = "本人".into();
            history = vec![version("1版 作成".into(), "1/10 11:20  本人が入力", String::new())];
            "登録"
        } else {
            let old = list.row_data(index as usize).expect("開いている行");
            stay = month_day(&old.date) == month_day(&e.date);
            if history.len() == 1 {
                history[0].detail = detail(&old).into();
            }
            history.push(version(format!("{}版 変更", history.len() + 1), "1/10 11:20  本人が変更", detail(&e)));
            "変更"
        };
        e.history = ModelRc::new(VecModel::from(history));
        data.set_entry_notice(format!("「{}」を{notice}しました", e.summary).into());
        data.set_can_undo(false);
        // 日付が同じなら、並びは変えない
        if stay {
            list.set_row_data(index as usize, e);
        } else {
            if index >= 0 {
                list.remove(index as usize);
            }
            insert(&list, e);
        }
        true
    });

    let deleted = Rc::new(RefCell::new(None));
    let (weak, list, bin) = (window.as_weak(), entries.clone(), deleted.clone());
    data.on_delete_entry(move |index| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let e = list.remove(index as usize);
        data.set_entry_notice(format!("「{}」を削除しました", e.summary).into());
        data.set_can_undo(true);
        *bin.borrow_mut() = Some(e);
    });
    let weak = window.as_weak();
    data.on_undo_delete(move || {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        if let Some(e) = deleted.borrow_mut().take() {
            data.set_entry_notice(format!("「{}」を戻しました", e.summary).into());
            insert(&entries, e);
        }
        data.set_can_undo(false);
    });
    turn
}

/// ミスチェックの、表記ゆれと二重登録。見本なので、押した行を消すだけ
fn mistakes(window: &AppWindow) {
    let data = window.global::<Data>();
    let act = |typo: bool, text: &'static str| {
        let weak = window.as_weak();
        move |i: i32| {
            let window = weak.unwrap();
            let data = window.global::<Data>();
            remember(&data);
            if text.starts_with("除外") {
                let pair = if typo {
                    data.get_typos().row_data(i as usize).map(|t| {
                        let whole = |s: &str| format!("{}{s}{}", t.head, t.tail);
                        kept(0, format!("{} と {}", whole(&t.was), whole(&t.now)), "")
                    })
                } else {
                    let twins = data.get_doubles().row_data(i as usize).map(|d| d.entries);
                    twins.and_then(|e| {
                        Some(kept(
                            1,
                            format!("{} と {}", e.row_data(0)?.name, e.row_data(1)?.name),
                            &format!("{}　{}円", e.row_data(0)?.date, e.row_data(0)?.amount),
                        ))
                    })
                };
                data.set_kept(ModelRc::new(VecModel::from_iter(data.get_kept().iter().chain(pair))));
            }
            if typo {
                data.set_typos(without(&data.get_typos(), i));
            } else {
                data.set_doubles(without(&data.get_doubles(), i));
            }
            told(&data, text.into());
        }
    };
    data.on_align_typo(act(true, "1件をそろえました"));
    data.on_keep_typo(act(true, "除外しました"));
    let remove = act(false, "1件を消しました");
    data.on_remove_double(move |i, _| remove(i));
    data.on_keep_double(act(false, "除外しました"));
    let weak = window.as_weak();
    data.on_undo_mistake(move || {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        let list = data.get_entries();
        if let Some(i) = ENTERED.take().and_then(|no| list.iter().position(|e| e.no == no)) {
            list.as_any().downcast_ref::<VecModel<Entry>>().expect("仕訳の一覧").remove(i);
        }
        if let Some((typos, doubles, rules, kept)) = LAST.take() {
            data.set_typos(typos);
            data.set_doubles(doubles);
            data.set_rules(rules);
            data.set_kept(kept);
        }
        told(&data, "元に戻しました".into());
        data.set_mistake_undo(false);
    });
    // 前に決めたものを2つ入れておく
    let before = vec![
        kept(0, "サーバー代 と サーバ代行".into(), ""),
        kept(1, "コーヒー豆 と 来客用コーヒー".into(), "6/3　1,180円"),
        kept(2, "駐車場".into(), "地代家賃 / 普通預金"),
    ];
    data.set_kept(ModelRc::new(VecModel::from(before)));
    count_missing(&data);
    let weak = window.as_weak();
    data.on_unkeep(move |i| {
        let window = weak.unwrap();
        let data = window.global::<Data>();
        remember(&data);
        let name = data.get_kept().row_data(i as usize).unwrap().name;
        if let Some(rule) = data.get_rules().iter().find(|r| r.name == name) {
            let off: Vec<_> = rule.months.iter().enumerate().filter(|(_, m)| *m == 5).map(|(m, _)| m).collect();
            off.into_iter().for_each(|m| rule.months.set_row_data(m, 3));
        } else if let Some(rule) = HIDDEN.with_borrow(|h| h.iter().find(|r| r.name == name).cloned()) {
            let mut all: Vec<_> = data.get_rules().iter().chain([rule]).collect();
            all.sort_by_key(|r| !r.months.iter().any(|m| m == 3));
            data.set_rules(ModelRc::new(VecModel::from(all)));
        }
        data.set_kept(without(&data.get_kept(), i));
        told(&data, format!("「{name}」を、要確認に戻しました"));
    });
}

type Snap = (ModelRc<Typo>, ModelRc<Double>, ModelRc<Rule>, ModelRc<Kept>);
thread_local! {
    static LAST: RefCell<Option<Snap>> = const { RefCell::new(None) };
    /// 行ごと出さないことにしたもの
    static HIDDEN: RefCell<Vec<Rule>> = const { RefCell::new(Vec::new()) };
    /// ミスチェックから入れた仕訳の番号
    static ENTERED: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
}

/// 元に戻すときのために、今の画面を写しておく
fn remember(data: &Data) {
    ENTERED.set(None);
    let copy = |r: Rule| Rule { months: ModelRc::new(VecModel::from_iter(r.months.iter())), ..r };
    let rules = ModelRc::new(VecModel::from_iter(data.get_rules().iter().map(copy)));
    LAST.set(Some((data.get_typos(), data.get_doubles(), rules, data.get_kept())));
}

fn told(data: &Data, text: String) {
    data.set_mistake_notice(text.into());
    data.set_mistake_undo(true);
    count_missing(data);
}

fn kept(kind: i32, name: String, reason: &str) -> Kept {
    Kept { kind, name: name.into(), reason: reason.into() }
}

fn without<T: Clone + 'static>(rows: &ModelRc<T>, i: i32) -> ModelRc<T> {
    ModelRc::new(VecModel::from_iter(rows.iter().enumerate().filter(|(n, _)| *n != i as usize).map(|(_, r)| r)))
}

fn legs(data: &Data, legs: &[(String, i64)]) -> ModelRc<Leg> {
    let account =
        |name: &str| data.get_accounts().iter().position(|a| a.kind >= 0 && a.name == name).map_or(-1, |i| i as i32);
    let amount = |n| if n == 0 { "".into() } else { yen(n).into() };
    ModelRc::new(VecModel::from_iter(legs.iter().map(|l| Leg { account: account(&l.0), amount: amount(l.1) })))
}

fn show_split(data: &Data, split: &Split) {
    data.set_debits(legs(data, &split.debits));
    data.set_credits(legs(data, &split.credits));
    data.set_gap("".into());
}

fn read_split(data: &Data) -> Result<Split, &'static str> {
    let side = |legs: ModelRc<Leg>| -> Option<Vec<_>> {
        let name = |i: i32| match data.get_accounts().row_data(i as usize) {
            Some(account) => account.name.to_string(),
            None => UNKNOWN.to_owned(),
        };
        legs.iter().map(|l| Some((name(l.account), parse(&l.amount)?))).collect()
    };
    let (Some(debits), Some(credits)) = (side(data.get_debits()), side(data.get_credits())) else {
        return Err("金額は1円以上の数字で");
    };
    if debits.iter().any(|d| credits.iter().any(|c| c.0 == d.0)) {
        return Err("借方と貸方に同じ科目があります");
    }
    let split = Split { debits, credits };
    if split.total() != split.credits.iter().map(|l| l.1).sum::<i64>() {
        return Err("借方と貸方の合計をそろえてください");
    }
    Ok(split)
}

/// `7/31` を読む
fn month_day(text: &str) -> Option<(u8, u8)> {
    let (month, day) = text.trim().split_once('/')?;
    let date = (month.parse().ok()?, day.parse().ok()?);
    ((1..=12).contains(&date.0) && (1..=31).contains(&date.1)).then_some(date)
}

/// `5000` や `5,000円` を読む
fn parse(text: &str) -> Option<i64> {
    text.replace([',', '円'], "").trim().parse().ok().filter(|n| *n > 0)
}

fn yen(n: i64) -> String {
    application::format_yen(n).trim_end_matches('円').to_owned()
}
