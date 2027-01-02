//! ミスチェックの見本。押した行を消すだけ
use super::{
    journal,
    review::{REJECTED, Review, spread},
    split::{Split, parse, show_split},
};
use presentation::ui::*;
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

type Snap = (ModelRc<Typo>, ModelRc<Double>, ModelRc<Rule>, ModelRc<Kept>);
thread_local! {
    static LAST: RefCell<Option<Snap>> = const { RefCell::new(None) };
    /// 行ごと出さないことにしたもの
    static HIDDEN: RefCell<Vec<Rule>> = const { RefCell::new(Vec::new()) };
    /// ミスチェックから入れた仕訳の番号
    static ENTERED: Cell<Option<i32>> = const { Cell::new(None) };
}

/// 2027年の分
pub fn fill(window: &AppWindow) {
    let rule = |name: &str, accounts: &str, amount: &str, months: [i32; 12]| Rule {
        name: name.into(),
        accounts: accounts.into(),
        amount: amount.into(),
        months: ModelRc::new(VecModel::from_iter(months)),
        ..Default::default()
    };
    let twin = |name: &str| Twin {
        date: "5/14".into(),
        name: name.into(),
        accounts: "水道光熱費 / 普通預金".into(),
        amount: "4,902".into(),
    };
    let typo = |head: &str, was: &str, now: &str, tail: &str, many| Typo {
        head: head.into(),
        was: was.into(),
        now: now.into(),
        tail: tail.into(),
        few: 1,
        many,
    };
    let data = window.global::<MistakeData>();
    data.set_rules(ModelRc::new(VecModel::from(vec![
        rule("家賃", "地代家賃 / 普通預金", "80,000", [1; 12]),
        rule("電気代", "水道光熱費 / 未払金", "5,820", [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 2]),
        rule("ガス代", "水道光熱費 / 普通預金", "4,902", [2; 12]),
        rule("水道代", "水道光熱費 / 普通預金", "4,660", [4, 1, 4, 1, 4, 1, 4, 1, 4, 3, 4, 1]),
        rule("携帯電話", "通信費 / 未払金", "4,980", [2; 12]),
        rule("国民年金", "事業主貸 / 普通預金", "17,000", [1, 1, 1, 1, 1, 1, 1, 3, 1, 1, 1, 1]),
        rule("税理士", "支払手数料 / 普通預金", "11,000", [4, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1, 3]),
        rule("自動車税", "租税公課 / 普通預金", "34,500", [4, 4, 4, 4, 1, 4, 4, 4, 4, 4, 4, 4]),
        rule("動画編集ソフト", "通信費 / 普通預金", "3,280", [1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3]),
    ])));
    data.set_typos(ModelRc::new(VecModel::from(vec![
        typo("Chat", "GTP", "GPT", "", 4),
        typo("インター", "ネト", "ネット", "料金", 5),
    ])));
    let twins = ModelRc::new(VecModel::from(vec![twin("みほんガス"), twin("ガス代")]));
    data.set_doubles(ModelRc::new(VecModel::from(vec![Double { entries: twins }])));
}

/// 今を6月の終わりにして、半年分だけ残す
pub fn half_year(window: &AppWindow) {
    let data = window.global::<MistakeData>();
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
    count_missing(window);
    let first: Vec<_> = data.get_rules().iter().map(|r| r.name).collect();
    for (i, name) in first.iter().enumerate() {
        let rules = data.get_rules();
        let dates = ModelRc::new(VecModel::from_iter((1..=12).map(|m| format!("{m}/28").into())));
        let steady = !["電気代", "ガス代", "水道代", "Suicaチャージ", "みなと企画 振込"].contains(&name.as_str());
        rules.set_row_data(i, Rule { dates, steady, ..rules.row_data(i).unwrap() });
    }
}

/// 2028年の分
pub fn next_year() -> ModelRc<Rule> {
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

pub fn wire(window: &AppWindow, review: &Rc<Review>) {
    wire_pairs(window, review);
    wire_months(window, review);
}

/// 表記ゆれと二重登録、除外済み
fn wire_pairs(window: &AppWindow, review: &Rc<Review>) {
    let data = window.global::<MistakeData>();
    let act = |typo: bool, keep: bool| {
        let weak = window.as_weak();
        move |i: i32| {
            let window = weak.unwrap();
            let data = window.global::<MistakeData>();
            let whole = |t: &Typo, s: &str| format!("{}{s}{}", t.head, t.tail);
            let text = if typo {
                data.get_typos().row_data(i as usize).map(|t| {
                    let (was, now) = (whole(&t, &t.was), whole(&t, &t.now));
                    if keep {
                        format!("「{was}」と「{now}」を除外しました")
                    } else {
                        format!("{}件を「{now}」にそろえました", t.few)
                    }
                })
            } else {
                data.get_doubles().row_data(i as usize).map(|d| {
                    let name = d.entries.row_data(0).map(|e| e.name).unwrap_or_default();
                    if keep {
                        format!("{}件を除外しました", d.entries.row_count())
                    } else {
                        format!("「{name}」を消しました")
                    }
                })
            };
            remember(&window);
            if keep {
                let pair = if typo {
                    data.get_typos()
                        .row_data(i as usize)
                        .map(|t| kept(0, format!("{} と {}", whole(&t, &t.was), whole(&t, &t.now)), ""))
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
            told(&window, text.unwrap_or_default());
        }
    };
    data.on_align_typo(act(true, false));
    data.on_keep_typo(act(true, true));
    let remove = act(false, false);
    data.on_remove_double(move |i, _| remove(i));
    data.on_keep_double(act(false, true));
    let (weak, undone) = (window.as_weak(), review.clone());
    window.global::<ToastData>().on_undo(move || {
        let window = weak.unwrap();
        let data = window.global::<MistakeData>();
        window.global::<ToastData>().invoke_show("元に戻しました".into(), false);
        if undone.undo() || journal::undo(&window) {
            return;
        }
        let list = window.global::<JournalData>().get_entries();
        if let Some(i) = ENTERED.take().and_then(|no| list.iter().position(|e| e.no == no)) {
            list.as_any().downcast_ref::<VecModel<Entry>>().expect("仕訳の一覧").remove(i);
        }
        if let Some((typos, doubles, rules, kept)) = LAST.take() {
            data.set_typos(typos);
            data.set_doubles(doubles);
            data.set_rules(rules);
            data.set_kept(kept);
        }
        count_missing(&window);
    });
    // 前に決めたものを2つ入れておく
    let before = vec![
        kept(0, "サーバー代 と サーバ代行".into(), ""),
        kept(1, "コーヒー豆 と 来客用コーヒー".into(), "6/3　1,180円"),
        kept(2, "駐車場".into(), "地代家賃 / 普通預金"),
    ];
    data.set_kept(ModelRc::new(VecModel::from(before)));
    count_missing(window);
    let weak = window.as_weak();
    data.on_unkeep(move |i| {
        let window = weak.unwrap();
        let data = window.global::<MistakeData>();
        remember(&window);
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
        told(&window, "要確認に戻しました".into());
    });
}

/// 抜け漏れ
fn wire_months(window: &AppWindow, review: &Rc<Review>) {
    let data = window.global::<MistakeData>();
    let clear = {
        let (weak, r) = (window.as_weak(), review.clone());
        // 「金額が不明」のカードがあれば、それを片付ける
        move |row: i32, month: usize, new: Option<i64>| {
            let rule = weak.unwrap().global::<MistakeData>().get_rules().row_data(row as usize).unwrap();
            r.act(&|s| {
                for o in &mut s.orders {
                    o.drafts.retain(|d| d.need != Need::Amount || !d.is(&rule.name, month));
                }
                // ユーザーが入れた金額なので、承認を待たずに帳簿へ入れる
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
    let going = Rc::new(Cell::new((0, 0)));
    let (go, w) = (going.clone(), weak.clone());
    data.on_enter_month(move |row, month| {
        go.set((row, month));
        let window = w.unwrap();
        let data = window.global::<MistakeData>();
        let rule = data.get_rules().row_data(row as usize).unwrap();
        let amount = if rule.steady { parse(&rule.amount).unwrap_or(0) } else { 0 };
        show_split(&window, &Split::new(&rule.accounts, amount));
        window.global::<JournalData>().set_entry(Entry {
            date: rule.dates.row_data(month as usize).unwrap(),
            summary: format!("{} {}月分", rule.name, month + 1).into(),
            ..Default::default()
        });
        window.global::<JournalData>().set_error("".into());
        window.global::<SplitData>().set_amount_first(true);
        window.global::<SplitData>().set_dirty(true);
    });
    data.on_month_entered(move || {
        let window = weak.unwrap();
        let (row, month) = going.get();
        remember(&window);
        let rule = f(row, month as usize, Some(1));
        rule.months.set_row_data(month as usize, 1);
        told(&window, format!("「{}」の{}月分を帳簿に入れました", rule.name, month + 1));
        ENTERED.set(window.global::<JournalData>().get_entries().iter().map(|e| e.no).max());
    });
    let (weak, f) = (window.as_weak(), clear);
    data.on_skip_month(move |row, month| {
        let window = weak.unwrap();
        remember(&window);
        let rule = f(row, month as usize, None);
        rule.months.set_row_data(month as usize, 5);
        told(&window, format!("「{}」の{}月は、なしにしました", rule.name, month + 1));
    });
    // 行ごと除外済みに移す
    let weak = window.as_weak();
    data.on_hide_rule(move |row| {
        let window = weak.unwrap();
        let data = window.global::<MistakeData>();
        remember(&window);
        let rule = data.get_rules().row_data(row as usize).unwrap();
        HIDDEN.with_borrow_mut(|h| {
            h.retain(|r| r.name != rule.name);
            h.push(rule.clone());
        });
        data.set_rules(without(&data.get_rules(), row));
        let added = kept(2, rule.name.to_string(), &rule.accounts);
        let all: Vec<_> = data.get_kept().iter().filter(|k| k.name != rule.name).chain([added]).collect();
        data.set_kept(ModelRc::new(VecModel::from(all)));
        told(&window, format!("「{}」は、もう出しません", rule.name));
    });
    let weak = window.as_weak();
    data.on_resume_month(move |row, month| {
        let window = weak.unwrap();
        let data = window.global::<MistakeData>();
        remember(&window);
        let rule = data.get_rules().row_data(row as usize).unwrap();
        rule.months.set_row_data(month as usize, 3);
        told(&window, format!("「{}」の{}月を、抜けに戻しました", rule.name, month + 1));
    });
}

pub fn count_missing(window: &AppWindow) {
    let data = window.global::<MistakeData>();
    let kinds: Vec<_> = data.get_kept().iter().map(|k| k.kind).collect();
    let count = |kind| kinds.iter().filter(|k| **k == kind).count() as i32;
    data.set_kept_counts(ModelRc::new(VecModel::from_iter((0..3).map(count))));
    let count = data.get_rules().iter().filter(|r| r.months.iter().any(|m| m == 3)).count();
    data.set_missing(count as i32);
    if window.global::<YearData>().get_year() == 2027 {}
}

/// 元に戻すときのために、今の画面を写しておく
fn remember(window: &AppWindow) {
    let data = window.global::<MistakeData>();
    ENTERED.set(None);
    journal::DELETED.take();
    REJECTED.take();
    let copy = |r: Rule| Rule { months: ModelRc::new(VecModel::from_iter(r.months.iter())), ..r };
    let rules = ModelRc::new(VecModel::from_iter(data.get_rules().iter().map(copy)));
    LAST.set(Some((data.get_typos(), data.get_doubles(), rules, data.get_kept())));
}

fn told(window: &AppWindow, text: String) {
    window.global::<ToastData>().invoke_show(text.into(), true);
    count_missing(window);
}

fn kept(kind: i32, name: String, reason: &str) -> Kept {
    Kept { kind, name: name.into(), reason: reason.into() }
}

fn without<T: Clone + 'static>(rows: &ModelRc<T>, i: i32) -> ModelRc<T> {
    ModelRc::new(VecModel::from_iter(rows.iter().enumerate().filter(|(n, _)| *n != i as usize).map(|(_, r)| r)))
}
