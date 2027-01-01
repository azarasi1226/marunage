//! 科目の一覧、検索、設定での追加と変更
use super::split::rename_in;
use presentation::ui::*;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

/// 用紙に印刷されていない科目。用紙の空欄に科目名を書く
const AS_IS: &str = "そのままの名前で載せる";
const REVENUE: i32 = 0;
const EXPENSE: i32 = 1;
const ASSET: i32 = 2;
const LIABILITY: i32 = 3;
const EQUITY: i32 = 4;

/// 分類ごとの、名前・読み・決算書の場所(名前と同じなら空)。
/// `-` で始まる科目は最初は選ぶときに出さない。`=` は計算に使うので変えられない
const ACCOUNTS: [&[(&str, &str, &str)]; 5] = [
    &[
        ("売上", "うりあげ", "売上(収入)金額"),
        ("-家事消費等", "かじしょうひとう", "売上(収入)金額"),
        ("雑収入", "ざつしゅうにゅう", "売上(収入)金額"),
        ("-貸倒引当金戻入額", "かしだおれひきあてきんもどしいれがく", "貸倒引当金の繰戻額"),
    ],
    &[
        ("仕入", "しいれ", "仕入金額"),
        ("租税公課", "そぜいこうか", ""),
        ("荷造運賃", "にづくりうんちん", ""),
        ("水道光熱費", "すいどうこうねつひ", ""),
        ("旅費交通費", "りょひこうつうひ", ""),
        ("通信費", "つうしんひ", ""),
        ("広告宣伝費", "こうこくせんでんひ", ""),
        ("接待交際費", "せったいこうさいひ", ""),
        ("損害保険料", "そんがいほけんりょう", ""),
        ("修繕費", "しゅうぜんひ", ""),
        ("消耗品費", "しょうもうひんひ", ""),
        ("減価償却費", "げんかしょうきゃくひ", ""),
        ("福利厚生費", "ふくりこうせいひ", ""),
        ("-給料賃金", "きゅうりょうちんぎん", ""),
        ("外注工賃", "がいちゅうこうちん", ""),
        ("利子割引料", "りしわりびきりょう", ""),
        ("地代家賃", "ちだいやちん", ""),
        ("-貸倒金", "かしだおれきん", ""),
        ("雑費", "ざっぴ", ""),
        ("諸会費", "しょかいひ", AS_IS),
        ("-期首商品棚卸高", "きしゅしょうひんたなおろしだか", ""),
        ("-期末商品棚卸高", "きまつしょうひんたなおろしだか", ""),
        ("-専従者給与", "せんじゅうしゃきゅうよ", ""),
        ("-貸倒引当金繰入額", "かしだおれひきあてきんくりいれがく", "貸倒引当金の繰入額"),
    ],
    &[
        ("現金", "げんきん", ""),
        ("-当座預金", "とうざよきん", ""),
        ("-定期預金", "ていきよきん", ""),
        ("普通預金", "ふつうよきん", "その他の預金"),
        ("-受取手形", "うけとりてがた", ""),
        ("売掛金", "うりかけきん", ""),
        ("-有価証券", "ゆうかしょうけん", ""),
        ("前払金", "まえばらいきん", ""),
        ("-貸付金", "かしつけきん", ""),
        ("-商品", "しょうひん", "棚卸資産"),
        ("-建物", "たてもの", ""),
        ("-建物附属設備", "たてものふぞくせつび", ""),
        ("-機械装置", "きかいそうち", ""),
        ("車両運搬具", "しゃりょううんぱんぐ", ""),
        ("工具器具備品", "こうぐきぐびひん", "工具 器具 備品"),
        ("-土地", "とち", ""),
        ("開業費", "かいぎょうひ", AS_IS),
        ("-仮払消費税等", "かりばらいしょうひぜいとう", AS_IS),
        ("-未収消費税等", "みしゅうしょうひぜいとう", AS_IS),
        ("=事業主貸", "じぎょうぬしかし", ""),
    ],
    &[
        ("-支払手形", "しはらいてがた", ""),
        ("買掛金", "かいかけきん", ""),
        ("借入金", "かりいれきん", ""),
        ("未払金", "みばらいきん", ""),
        ("前受金", "まえうけきん", ""),
        ("預り金", "あずかりきん", ""),
        ("-貸倒引当金", "かしだおれひきあてきん", ""),
        ("-仮受消費税等", "かりうけしょうひぜいとう", AS_IS),
        ("-未払消費税等", "みばらいしょうひぜいとう", AS_IS),
    ],
    &[("=事業主借", "じぎょうぬしかり", ""), ("=元入金", "もといれきん", "")],
];

/// 口座や支払い方法を選ぶときに添える説明
fn note(name: &str) -> &'static str {
    match name {
        "事業主借" => "個人の財布・口座・カード",
        "未払金" => "事業用のカードなど、後払い",
        "普通預金" => "事業用の口座",
        "現金" => "事業用の現金",
        _ => "",
    }
}

pub fn fill(window: &AppWindow) {
    let data = window.global::<AccountData>();
    let mut list = Vec::new();
    for (kind, rows) in ACCOUNTS.iter().enumerate() {
        for &(text, reading, place) in *rows {
            let name = text.trim_start_matches(['-', '=']);
            list.push(Account {
                note: note(name).into(),
                name: name.into(),
                reading: reading.into(),
                kind: kind as i32,
                place: if place.is_empty() { name } else { place }.into(),
                shown: !text.starts_with('-'),
                fixed: text.starts_with('='),
                own: false,
                share: if matches!(name, "地代家賃" | "水道光熱費") { "35" } else { "" }.into(),
            });
        }
    }
    let own = [
        ("支払手数料", "しはらいてすうりょう", EXPENSE, AS_IS, true),
        ("研修費", "けんしゅうひ", EXPENSE, AS_IS, false),
        ("みどり銀行", "みどりぎんこう", ASSET, "その他の預金", true),
    ];
    list.extend(own.map(|(name, reading, kind, place, shown)| Account {
        name: name.into(),
        reading: reading.into(),
        kind,
        place: place.into(),
        shown,
        own: true,
        ..Default::default()
    }));
    window.global::<BooksData>().set_ledger(list.iter().position(|a| a.name == "普通預金").unwrap_or(0) as i32);
    let find = |name: &str| list.iter().position(|a| a.name == name).map_or(-1, |i| i as i32);
    data.set_draw(find("事業主貸"));
    data.set_loan(find("事業主借"));
    data.set_accounts(ModelRc::new(VecModel::from(list)));
    data.set_as_is(AS_IS.into());
    chart(window);
}

fn groups(window: &AppWindow, hit: impl Fn(&Account) -> bool) -> Vec<AccountGroup> {
    let data = window.global::<AccountData>();
    let ids = |kind| {
        let accounts = data.get_accounts();
        let hits = accounts.iter().enumerate().filter(|(_, a)| a.kind == kind && hit(a)).map(|(i, _)| i as i32);
        VecModel::from_iter(hits)
    };
    // 資本は事業主借と元入金だけなので、足せない
    (0..=EQUITY)
        .map(|kind| AccountGroup { kind, ids: ModelRc::new(ids(kind)), addable: kind != EQUITY, wide: false })
        .collect()
}

/// 設定の一覧を作り直す
fn chart(window: &AppWindow) {
    let data = window.global::<AccountData>();
    data.set_charts(ModelRc::new(VecModel::from(groups(window, |_| true))));
}

/// 帳票のどの部分に載るか。例: 貸借対照表の資産の部
fn part(kind: i32, place: &str) -> &'static str {
    match (kind, place) {
        (REVENUE, _) | (EXPENSE, "専従者給与" | "貸倒引当金の繰入額") => "損益計算書",
        (EXPENSE, "仕入金額" | "期首商品棚卸高" | "期末商品棚卸高") => "損益計算書の売上原価",
        (EXPENSE, _) => "損益計算書の経費",
        (ASSET, _) => "貸借対照表の資産の部",
        (LIABILITY, _) => "貸借対照表の負債の部",
        _ => "貸借対照表の資本の部",
    }
}

/// 自分で足した科目を載せられる場所。空欄と、標準の科目の場所
fn places(kind: i32) -> Vec<SharedString> {
    // 収益には空欄がなく、売上に合計するしかない
    if kind == REVENUE {
        return vec![guess(kind, "").into()];
    }
    let mut list: Vec<SharedString> = vec![AS_IS.into()];
    for &(text, _, place) in ACCOUNTS[kind as usize] {
        let place = if place.is_empty() { text.trim_start_matches(['-', '=']) } else { place };
        if !text.starts_with('=') && !list.iter().any(|p| p == place) {
            list.push(place.into());
        }
    }
    list
}

/// 名前から決算書の場所の見当を付ける。本物ではAIが候補を出す
fn guess(kind: i32, name: &str) -> &'static str {
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    match kind {
        REVENUE => "売上(収入)金額",
        EXPENSE if has(&["仕入"]) => "仕入金額",
        ASSET if has(&["銀行", "預金", "信金", "口座"]) => "その他の預金",
        LIABILITY if has(&["カード", "未払"]) => "未払金",
        LIABILITY if has(&["ローン", "借入"]) => "借入金",
        _ => AS_IS,
    }
}

fn set_place(window: &AppWindow, place: &str) {
    let data = window.global::<AccountData>();
    let at = data.get_places().iter().position(|p| p == place);
    data.set_account_place(at.map_or(-1, |i| i as i32));
}

pub fn wire(window: &AppWindow, renamed: impl Fn(&str, &str) + 'static, drafted: impl Fn(&str) -> bool + 'static) {
    let data = window.global::<AccountData>();
    let weak = window.as_weak();
    let w = window.as_weak();
    data.on_part(move |i| {
        let window = w.unwrap();
        let data = window.global::<AccountData>();
        part(data.get_account_kind(), &data.get_places().row_data(i as usize).unwrap_or_default()).into()
    });
    data.on_search_account(move |text, used, scope, except| {
        let window = weak.unwrap();
        let data = window.global::<AccountData>();
        let text = text.trim();
        let entries = window.global::<JournalData>().get_entries();
        let legs = entries.iter().flat_map(|e| e.debits.iter().chain(e.credits.iter()).collect::<Vec<_>>());
        let seen: Vec<_> = legs.filter_map(|l| data.get_accounts().row_data(l.account as usize)).collect();
        let mut hits = groups(&window, |a| {
            let listed = if used { seen.iter().any(|s| s.name == a.name) } else { a.shown || !text.is_empty() };
            let owner = ["事業主貸", "事業主借"].contains(&a.name.as_str());
            let listed = listed
                && match scope {
                    3 => !a.note.is_empty() || a.name == "みどり銀行",
                    4 => !owner,
                    5 => !owner || !text.is_empty(),
                    _ => true,
                };
            let apart =
                except.iter().any(|i| data.get_accounts().row_data(i as usize).is_some_and(|e| e.name == a.name));
            listed && !apart && (a.name.contains(text) || a.reading.contains(text))
        });
        hits.retain(|g| {
            g.ids.row_count() > 0
                && match scope {
                    1 => g.kind == ASSET || g.kind == LIABILITY,
                    2 => g.kind == EXPENSE,
                    _ => true,
                }
        });
        hits.iter_mut().for_each(|g| g.wide = scope == 3);
        // Enterで決まる科目。普段使うものを先にする
        let accounts = data.get_accounts();
        let ids: Vec<i32> = hits.iter().flat_map(|g| g.ids.iter().collect::<Vec<_>>()).collect();
        let shown = ids.iter().find(|id| accounts.row_data(**id as usize).is_some_and(|a| a.shown));
        let first = shown.or(ids.first()).filter(|_| !text.is_empty());
        data.set_hit(first.copied().unwrap_or(-1));
        data.set_hits(ModelRc::new(VecModel::from(hits)));
    });
    let accounts = data.get_accounts();
    data.on_show_account(move |id| {
        if let Some(account) = accounts.row_data(id as usize).filter(|a| !a.shown) {
            accounts.set_row_data(id as usize, Account { shown: true, ..account });
        }
    });
    let weak = window.as_weak();
    data.on_move_hit(move |step| {
        let window = weak.unwrap();
        let data = window.global::<AccountData>();
        let ids: Vec<i32> = data.get_hits().iter().flat_map(|g| g.ids.iter().collect::<Vec<_>>()).collect();
        let at = ids.iter().position(|id| *id == data.get_hit()).map_or(0, |i| i as i32 + step);
        if let Some(id) = ids.get(at.clamp(0, ids.len().max(1) as i32 - 1) as usize) {
            data.set_hit(*id);
        }
    });

    let weak = window.as_weak();
    data.on_open_account(move |kind, id| {
        let window = weak.unwrap();
        let data = window.global::<AccountData>();
        let same = (data.get_account_kind(), data.get_account_open()) == (kind, id);
        if data.get_account_kind() >= 0 && data.get_account_dirty() {
            if !same {
                let held = window.global::<Held>();
                held.set_urge(held.get_urge() + 1);
            }
            return;
        }
        if same {
            data.set_account_kind(-1);
            return;
        }
        let account = data.get_accounts().row_data(id as usize);
        let new = Account { kind, place: guess(kind, "").into(), own: true, shown: true, ..Default::default() };
        let account = account.unwrap_or(new);
        let ids = data.get_charts().row_data(kind as usize).unwrap_or_default().ids;
        data.set_account_at(ids.iter().position(|i| i == id).map_or(-1, |i| i as i32));
        // 標準の科目の場所は用紙で決まっているので、選ばせない
        let places = if account.own { places(kind) } else { vec![account.place.clone()] };
        data.set_places(ModelRc::new(VecModel::from(places)));
        set_place(&window, &account.place);
        data.set_account_placed(id >= 0);
        data.set_account_name(account.name);
        data.set_account_shown(account.shown);
        data.set_account_fixed(account.fixed);
        data.set_account_own(account.own && id >= 0);
        data.set_account_dirty(false);
        data.set_account_error("".into());
        data.set_account_open(id);
        data.set_account_kind(kind);
    });
    let weak = window.as_weak();
    data.on_close_account(move || {
        let window = weak.unwrap();
        let data = window.global::<AccountData>();
        data.set_account_dirty(false);
        data.set_account_kind(-1);
    });
    let weak = window.as_weak();
    data.on_account_named(move || {
        let window = weak.unwrap();
        let data = window.global::<AccountData>();
        data.set_account_dirty(true);
        data.set_account_error("".into());
        if !data.get_account_placed() {
            set_place(&window, guess(data.get_account_kind(), &data.get_account_name()));
        }
    });
    let weak = window.as_weak();
    data.on_save_account(move || {
        let window = weak.unwrap();
        let data = window.global::<AccountData>();
        let (id, kind, accounts) = (data.get_account_open(), data.get_account_kind(), data.get_accounts());
        let name = data.get_account_name().trim().to_owned();
        let taken = accounts.iter().enumerate().any(|(i, a)| a.kind >= 0 && i as i32 != id && a.name == name);
        let error = match name.as_str() {
            "" => "名前を入れてください",
            _ if name.contains([' ', '　', '/', '+']) => "名前に空白と / + は使えません",
            _ if taken => "同じ名前の科目があります",
            _ => "",
        };
        data.set_account_error(error.into());
        if !error.is_empty() {
            return;
        }
        let old = accounts.row_data(id as usize);
        let before = old.as_ref().map(|a| a.name.to_string());
        let account = Account {
            note: "".into(),
            name: name.as_str().into(),
            // 名前を変えたら、前の読みでは探せないようにする
            reading: old.as_ref().filter(|a| a.name == name).map(|a| a.reading.clone()).unwrap_or_default(),
            kind,
            place: data.get_places().row_data(data.get_account_place() as usize).unwrap_or_default(),
            shown: data.get_account_shown(),
            fixed: false,
            own: old.as_ref().is_none_or(|a| a.own),
            share: old.as_ref().map_or("".into(), |a| a.share.clone()),
        };
        match before {
            Some(before) => {
                accounts.set_row_data(id as usize, account);
                if before != name {
                    let rules = window.global::<MistakeData>().get_rules();
                    for (i, mut rule) in rules.iter().enumerate().collect::<Vec<_>>() {
                        rule.accounts = rename_in(&rule.accounts, &before, &name).into();
                        rules.set_row_data(i, rule);
                    }
                    renamed(&before, &name);
                }
            }
            None => accounts.as_any().downcast_ref::<VecModel<Account>>().expect("科目の一覧").push(account),
        }
        data.set_account_dirty(false);
        data.set_account_kind(-1);
        chart(&window);
    });
    let weak = window.as_weak();
    data.on_delete_account(move || {
        let window = weak.unwrap();
        let data = window.global::<AccountData>();
        let (id, accounts) = (data.get_account_open(), data.get_accounts());
        let Some(account) = accounts.row_data(id as usize) else { return };
        let entered = window
            .global::<JournalData>()
            .get_entries()
            .iter()
            .any(|e| e.debits.iter().chain(e.credits.iter()).any(|l| l.account == id));
        if entered || drafted(&account.name) {
            data.set_account_error(
                "使っている仕訳があるので消せません。「仕訳の候補に出さない」にチェックを入れてください".into(),
            );
            return;
        }
        accounts.set_row_data(id as usize, Account { kind: -1, ..account });
        data.set_account_dirty(false);
        data.set_account_kind(-1);
        chart(&window);
    });
}
