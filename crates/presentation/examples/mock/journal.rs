//! 仕訳と総勘定元帳の見本
use super::{books::Books, review::REJECTED, split::*};
use presentation::ui::*;
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

type Row = (i32, &'static str, &'static str, &'static str, &'static str, i64);

thread_local! {
    /// 直前に消した仕訳
    pub static DELETED: RefCell<Option<Entry>> = const { RefCell::new(None) };
}

const ENTRIES: [Row; 14] = [
    (14, "3/20", "携帯電話 3月分", "", "通信費 / 未払金", 4980),
    (13, "3/13", "電気代 3月分", "", "水道光熱費 / 普通預金", 6200),
    (12, "3/10", "カード引き落とし", "", "未払金 / 普通預金", 4980),
    (11, "2/29", "専従者給与 2月分", "", "専従者給与 / 普通預金", 50_000),
    (10, "2/27", "家賃 2月分", "みどり不動産", "地代家賃 / 普通預金", 80_000),
    (9, "2/25", "売上 1月分", "あおば商事", "普通預金 359160 + 事業主貸 40840 / 売上", 400_000),
    (8, "2/20", "携帯電話 2月分", "", "通信費 / 未払金", 4980),
    (7, "2/13", "電気代 2月分", "", "水道光熱費 / 普通預金", 6900),
    (6, "2/10", "カード引き落とし", "", "未払金 / 普通預金", 18_000),
    (5, "1/31", "専従者給与 1月分", "", "専従者給与 / 普通預金", 50_000),
    (4, "1/27", "家賃 1月分", "みどり不動産", "地代家賃 / 普通預金", 80_000),
    (3, "1/25", "売上 12月分", "あおば商事", "普通預金 359160 + 事業主貸 40840 / 売上", 400_000),
    (2, "1/20", "携帯電話 1月分", "", "通信費 / 未払金", 4980),
    (1, "1/13", "電気代 1月分", "", "水道光熱費 / 普通預金", 6400),
];

/// 2027年の貸借対照表から、事業主貸を除いて移した残高
const OPENING: &str = "普通預金 708000 + 商品 80000 + 車両運搬具 200000 / 未払金 18000 + 元入金 970000";

/// 1年分の帳簿
struct Year {
    /// 人が入れた仕訳。開いていない間だけ、ここに置く
    human: RefCell<Vec<Entry>>,
    shares: Vec<Entry>,
    opening: Entry,
    books: Books,
}

/// 総勘定元帳。最初の残高は、決算書の金額から一覧にある仕訳の分を戻して決める
fn ledger(
    window: &AppWindow,
    entries: Rc<VecModel<Entry>>,
    year: &Year,
    first: Posting,
) -> Box<dyn Fn(i32) -> ModelRc<Posting>> {
    let shares = year.shares.clone();
    let human = year.human.borrow().clone();
    // 自動の行は、一覧に出していなくても元帳には載せる
    let at_first = || shares.iter().chain(&human);
    let shares = year.shares.clone();
    let entered =
        move || shares.clone().into_iter().chain(entries.iter().filter(|e| e.auto == Auto::None).collect::<Vec<_>>());
    let accounts = window.global::<AccountData>().get_accounts();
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

/// 摘要、取引先、科目に、空白で区切った言葉がすべてある仕訳だけを出す
pub fn search(window: &AppWindow, word: &str) {
    let data = window.global::<JournalData>();
    data.set_query(word.into());
    let hit = |e: &Entry| {
        let all = format!("{} {} {}", e.summary, e.partner, e.accounts);
        word.split_whitespace().all(|w| all.contains(w))
    };
    let found: Vec<_> = data.get_entries().iter().filter(hit).collect();
    data.set_entries(ModelRc::new(VecModel::from(found)));
}

/// 仕訳の画面の、保存と削除。年を切り替える手続きを返す
pub fn wire(window: &AppWindow, selected: i32) -> impl Fn(i32) + use<> {
    let data = window.global::<JournalData>();
    let version = |title: String, made: &str, detail: String| Version {
        title: title.into(),
        made: made.into(),
        detail: detail.into(),
    };
    let fill = |e: &mut Entry, window: &AppWindow, split: &Split| {
        (e.debits, e.credits) = (legs(window, &split.debits), legs(window, &split.credits));
        e.accounts = split.line().into();
        e.amount = yen(split.total()).into();
    };
    let sample = |year: i32, &(no, date, summary, partner, accounts, amount): &(i32, &str, &str, &str, &str, i64)| {
        let (month, day) = month_day(date).expect("見本の日付");
        let made = format!("{year}-{month:02}-{day:02} 21:04");
        let first = version("1版 作成".into(), &made, String::new());
        let mut e = Entry {
            no,
            date: date.into(),
            summary: summary.into(),
            partner: partner.into(),
            history: ModelRc::new(VecModel::from(vec![first])),
            ..Default::default()
        };
        fill(&mut e, window, &Split::new(accounts, amount));
        e
    };
    let entries = Rc::new(VecModel::from_iter(
        [
            (51, "6/30", "生活費", "", "事業主貸 / 普通預金", 200_000),
            (50, "6/30", "デザイン 6月分", "つきみデザイン", "外注工賃 50000 + 支払手数料 440 / 普通預金", 50_440),
            (49, "6/27", "家賃 6月分", "みどり不動産", "地代家賃 / 普通預金", 80_000),
            (48, "6/25", "売上 5月分", "あおば商事", "普通預金 359160 + 事業主貸 40840 / 売上", 400_000),
            (47, "6/20", "携帯電話 6月分", "", "通信費 / 未払金", 4980),
            (52, "6/15", "カード引き落とし", "", "未払金 / 普通預金", 25_000),
            (46, "6/13", "電気代 6月分", "", "水道光熱費 / 普通預金", 5200),
            (45, "6/10", "SUICA", "", "旅費交通費 / 未払金", 5000),
            (44, "6/10", "SUICA", "", "旅費交通費 / 未払金", 5000),
            (43, "6/9", "プリンターのインク", "", "消耗品費 / 未払金", 3480),
            (42, "6/8", "駐車場", "", "旅費交通費 / 未払金", 3000),
        ]
        .iter()
        .map(|e| sample(2027, e)),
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
        fill(&mut e, window, &Split::new(accounts, amount));
        e
    };
    let shares = [
        auto(-4, "12/31", "年初の在庫を費用へ", "", Auto::Stock, "期首商品棚卸高 / 商品", 100_000),
        auto(-5, "12/31", "年末の在庫を費用から外す", "", Auto::Stock, "商品 / 期末商品棚卸高", 80_000),
        auto(-1, "12/31", "地代家賃の私用分", "480,000円の65%", Auto::Share, "事業主貸 / 地代家賃", 312_000),
        auto(-2, "12/31", "水道光熱費の私用分", "62,000円の65%", Auto::Share, "事業主貸 / 水道光熱費", 40_300),
    ];
    let opening = auto(
        -3,
        "1/1",
        "開始残高",
        "",
        Auto::Opening,
        "普通預金 500000 + 商品 100000 + 車両運搬具 200000 / 未払金 30000 + 元入金 770000",
        0,
    );
    let share = |no, name: &str, all: i64| {
        auto(
            no,
            "12/31",
            &format!("{name}の私用分"),
            &format!("{}円の65%", yen(all)),
            Auto::Share,
            &format!("事業主貸 / {name}"),
            all * 65 / 100,
        )
    };
    let next = {
        let shares = vec![share(-1, "地代家賃", 160_000), share(-2, "水道光熱費", 19_500)];
        let opening = auto(-3, "1/1", "前の年からの繰り越し", "", Auto::CarryOver, OPENING, 0);
        let human: Vec<_> = ENTRIES.iter().map(|e| sample(2028, e)).collect();
        let all: Vec<_> = human.iter().chain(&shares).cloned().collect();
        Year { books: Books::sum(window, &opening, &all), human: RefCell::new(human), shares, opening }
    };
    let this = Year {
        human: RefCell::new(entries.iter().collect()),
        shares: shares.to_vec(),
        opening,
        books: Books::read(window),
    };
    data.set_entries(entries.clone().into());
    let ledgers = [
        ledger(window, entries.clone(), &this, Posting { summary: "5月までの残高".into(), ..Default::default() }),
        ledger(
            window,
            entries.clone(),
            &next,
            Posting {
                no: -3, date: "1/1".into(), summary: "前の年からの繰り越し".into(), ..Default::default()
            },
        ),
    ];
    let weak = window.as_weak();
    window.global::<BooksData>().on_posting_months(|_| ModelRc::from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]));
    window
        .global::<BooksData>()
        .on_postings(move |id, _| ledgers[(weak.unwrap().global::<YearData>().get_year() - 2027) as usize](id));
    let years = Rc::new([this, next]);
    let (weak, list, all) = (window.as_weak(), entries.clone(), years.clone());
    data.on_switch_auto(move |on| {
        let window = weak.unwrap();
        let data = window.global::<JournalData>();
        let year = &all[(window.global::<YearData>().get_year() - 2027) as usize];
        let human: Vec<Entry> = list.iter().filter(|e| e.auto == Auto::None).collect();
        // 年末の分はまとめてたたみ、年始の1行はいつも出す
        let head = Entry {
            no: i32::MIN,
            date: "12/31".into(),
            summary: format!("自動の仕訳 {}件", year.shares.len()).into(),
            auto: Auto::Folded,
            ..Default::default()
        };
        let first = if on { &year.shares[..] } else { &[] };
        let rows = [head].into_iter().chain(first.iter().cloned()).chain(human).chain([year.opening.clone()]);
        list.set_vec(rows.collect::<Vec<_>>());
        data.set_show_auto(on);
        let months = list.iter().filter(|e| e.auto == Auto::None);
        let months: BTreeSet<i32> = months.filter_map(|e| e.date.split('/').next()?.parse().ok()).collect();
        data.set_months(ModelRc::new(VecModel::from_iter(months)));
    });
    data.invoke_switch_auto(false);
    let (weak, list) = (window.as_weak(), entries.clone());
    let turn = move |year: i32| {
        let window = weak.unwrap();
        let data = window.global::<JournalData>();
        *years[(window.global::<YearData>().get_year() - 2027) as usize].human.borrow_mut() =
            list.iter().filter(|e| e.auto == Auto::None).collect();
        window.global::<YearData>().set_year(year);
        let now = &years[(year - 2027) as usize];
        list.set_vec(now.human.borrow().clone());
        now.books.show(&window);
        window.global::<ToastData>().invoke_hide();
        data.invoke_switch_auto(data.get_show_auto());
    };

    let weak = window.as_weak();
    let list = entries.clone();
    let find = window.as_weak();
    data.on_find_entry(move |no| {
        // 自動の行は、出してから探す
        if no < 0 {
            find.unwrap().global::<JournalData>().invoke_switch_auto(true);
        }
        list.iter().position(|e| e.no == no).map_or(-1, |i| i as i32)
    });
    data.on_open_entry(move |e| {
        let window = weak.unwrap();
        let data = window.global::<JournalData>();
        // 一覧の中身を書き換えないように、写しを直してもらう
        let copy = |legs: &ModelRc<Leg>| ModelRc::new(VecModel::from_iter(legs.iter()));
        if e.no == 0 {
            let blank = || ModelRc::new(VecModel::from(vec![Leg { account: -1, amount: "".into() }]));
            window.global::<SplitData>().set_debits(blank());
            window.global::<SplitData>().set_credits(blank());
            window.global::<SplitData>().set_gap("".into());
        } else {
            window.global::<SplitData>().set_debits(copy(&e.debits));
            window.global::<SplitData>().set_credits(copy(&e.credits));
            window.global::<SplitData>().set_gap("".into());
        }
        data.set_entry(e);
        data.set_error("".into());
        data.set_marked(false);
        window.global::<SplitData>().set_dirty(false);
        window.global::<SplitData>().set_amount_first(false);
    });
    data.invoke_open_entry(entries.row_data(selected as usize).unwrap_or_default());
    let weak = window.as_weak();
    window.global::<Data>().on_held(move || {
        let window = weak.unwrap();
        let (data, held) = (window.global::<JournalData>(), window.global::<Held>());
        let open = data.get_selected() >= 0 || data.get_adding();
        let writing = open && window.global::<SplitData>().get_dirty();
        if writing {
            held.set_urge(held.get_urge() + 1);
        }
        writing
    });
    let weak = window.as_weak();
    data.on_copy_entry(move || {
        let window = weak.unwrap();
        let data = window.global::<JournalData>();
        data.set_entry(Entry { no: 0, date: "".into(), history: ModelRc::default(), ..data.get_entry() });
        data.set_error("".into());
        data.set_marked(false);
        window.global::<SplitData>().set_dirty(true);
    });

    let (weak, list) = (window.as_weak(), entries.clone());
    data.on_save_entry(move |index| {
        let window = weak.unwrap();
        let data = window.global::<JournalData>();
        let mut e = data.get_entry();
        let split = read_split(&window).and_then(|split| {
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
        // 空の欄は、言葉ではなく赤い枠で、まとめて知らせる
        let lacks = e.date.is_empty() || e.summary.is_empty() || lacks_legs(&window);
        data.set_marked(split.is_err() || lacks);
        data.set_error(split.as_ref().err().filter(|_| !lacks).copied().unwrap_or_default().into());
        let Ok(split) = split else { return false };
        fill(&mut e, &window, &split);
        let detail = |e: &Entry| format!("{}  {}円", e.accounts, e.amount);
        let mut stay = false;
        let mut history: Vec<_> = e.history.iter().collect();
        let notice = if index < 0 {
            e.no = list.iter().map(|o| o.no).max().unwrap_or(0) + 1;
            history = vec![version("1版 作成".into(), "2028-01-10 11:20", String::new())];
            "登録"
        } else {
            let old = list.row_data(index as usize).expect("開いている行");
            stay = month_day(&old.date) == month_day(&e.date);
            if history.len() == 1 {
                history[0].detail = detail(&old).into();
            }
            history.push(version(format!("{}版 変更", history.len() + 1), "2028-01-10 11:20", detail(&e)));
            "変更"
        };
        e.history = ModelRc::new(VecModel::from(history));
        tell(&window, &e, notice);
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

    let (weak, list) = (window.as_weak(), entries);
    data.on_delete_entry(move |index| {
        let e = list.remove(index as usize);
        tell(&weak.unwrap(), &e, "削除");
        DELETED.set(Some(e));
        REJECTED.take();
    });
    turn
}

/// 日付の新しい順に入れる
fn insert(entries: &VecModel<Entry>, e: Entry) {
    let at = entries.iter().position(|o| month_day(&o.date) <= month_day(&e.date));
    entries.insert(at.unwrap_or(entries.row_count()), e);
}

/// したことを知らせる。「元に戻す」を付けるのは、消したときだけ
fn tell(window: &AppWindow, e: &Entry, what: &str) {
    let text = format!("{}「{}」{}円を{what}しました", e.date, e.summary, e.amount);
    window.global::<ToastData>().invoke_show(text.into(), what == "削除");
}

/// 直前に消した仕訳があれば、一覧に戻す
pub fn undo(window: &AppWindow) -> bool {
    let Some(e) = DELETED.take() else { return false };
    let data = window.global::<JournalData>();
    let list = data.get_entries();
    let opened = list.row_data(data.get_selected() as usize).map(|e| e.no);
    insert(list.as_any().downcast_ref().expect("仕訳の一覧"), e);
    // 行が増えても、開いている仕訳はそのまま開いておく
    data.set_selected(opened.and_then(|no| list.iter().position(|e| e.no == no)).map_or(-1, |i| i as i32));
    true
}
