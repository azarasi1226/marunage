//! 設定の見本。開始残高、家事按分、AI、バックアップ
use super::split::{parse, yen};
use presentation::ui::*;
use slint::{ComponentHandle, Model, ModelRc, Timer, VecModel};
use std::time::Duration;

pub fn fill(window: &AppWindow) {
    ai_choices(window);
    let accounts = window.global::<AccountData>().get_accounts();
    let find = |name: &str| accounts.iter().position(|a| a.name == name).map_or(-1, |i| i as i32);
    let leg = |name: &str, amount: &str| Leg { account: find(name), amount: amount.into() };
    let opening = window.global::<OpeningData>();
    opening.set_rows(ModelRc::new(VecModel::from(vec![
        leg("普通預金", "500,000"),
        leg("商品", "100,000"),
        leg("車両運搬具", "200,000"),
        leg("未払金", "30,000"),
    ])));
    opening.set_year(2027);
    let years: Vec<slint::SharedString> = (2021..=2027).rev().map(|y| format!("{y}年").into()).collect();
    opening.set_years(ModelRc::from(years.as_slice()));
    opening.set_capital("770,000円".into());
    let saved = |made: &str, auto| Backup { made: made.into(), auto };
    let backup = window.global::<BackupData>();
    backup.set_backups(ModelRc::new(VecModel::from(vec![
        saved("2027-07-31 01:46", true),
        saved("2027-07-30 18:26", true),
        saved("2027-07-29 23:35", false),
        saved("2027-07-29 20:12", true),
        saved("2027-07-28 14:50", true),
    ])));
    backup.set_folder("C:\\Users\\user\\Documents\\まるなげ会計".into());
}

fn ai_choices(window: &AppWindow) {
    let ai = |name: &str, tool: &str, plan: &str, key: &str| AiChoice {
        name: name.into(),
        tool: tool.into(),
        keyed: true,
        plan_url: plan.into(),
        key_url: key.into(),
        ..Default::default()
    };
    let claude = ai(
        "Claude",
        "Claude Code",
        "https://code.claude.com/docs/ja/setup",
        "https://platform.claude.com/settings/keys",
    );
    let choices = vec![
        AiChoice { link: AiLink::Plan, ..claude },
        ai("ChatGPT", "Codex", "https://developers.openai.com/codex/cli", "https://platform.openai.com/api-keys"),
        ai("Gemini", "", "", "https://aistudio.google.com/apikey"),
        ai("Grok", "Grok Build", "https://docs.x.ai/build/overview", "https://console.x.ai"),
        ai("DeepSeek", "", "", "https://platform.deepseek.com/api_keys"),
        AiChoice { custom: true, ..ai("ほかのAI", "", "", "") },
        AiChoice { home: true, keyed: false, ..ai("このPCの中のAI", "Ollama", "https://ollama.com/download", "") },
    ];
    let data = window.global::<AiData>();
    data.set_choices(ModelRc::new(VecModel::from(choices)));
    data.set_chosen(0);
    let models = ["qwen3-vl:8b", "gemma4:12b"].map(slint::SharedString::from);
    data.set_models(ModelRc::from(models));
}

fn change(window: &AppWindow, f: impl Fn(usize, AiChoice) -> AiChoice) {
    let choices = window.global::<AiData>().get_choices();
    for (i, choice) in choices.iter().enumerate() {
        choices.set_row_data(i, f(i, choice));
    }
}

/// 本番と同じに、Claudeのほかは「準備中」にする
pub fn only_claude(window: &AppWindow) {
    change(window, |i, choice| AiChoice { soon: i > 0, keyed: i > 0 && !choice.home, ..choice });
}

pub fn unlink(window: &AppWindow) {
    change(window, |_, choice| AiChoice { link: AiLink::None, ..choice });
    window.global::<AiData>().set_chosen(-1);
}

/// つなぐと、1秒待ってつながったことにする。
/// 契約で使うものは、1回目は見つからなかったことにする。キーは `x` だけを違うものとする
fn ai(window: &AppWindow) {
    fn join(weak: &slint::Weak<AppWindow>, i: i32, link: AiLink, error: &'static str) {
        weak.unwrap().global::<AiData>().set_finding(true);
        let weak = weak.clone();
        Timer::single_shot(Duration::from_secs(1), move || {
            let window = weak.unwrap();
            let data = window.global::<AiData>();
            data.set_finding(false);
            data.set_error(error.into());
            if error.is_empty() {
                set_link(&data, i, link);
                data.set_chosen(i);
                data.set_joining(-1);
            }
        });
    }
    fn set_link(data: &AiData, i: i32, link: AiLink) {
        let (choices, i) = (data.get_choices(), i as usize);
        let choice = choices.row_data(i).expect("選んだAI");
        choices.set_row_data(i, AiChoice { link, ..choice });
    }
    let data = window.global::<AiData>();
    let (weak, tried) = (window.as_weak(), std::cell::RefCell::new(std::collections::HashSet::new()));
    data.on_check(move |i| {
        let choice = weak.unwrap().global::<AiData>().get_choices().row_data(i as usize).expect("選んだAI");
        let link = if choice.home { AiLink::Home } else { AiLink::Plan };
        let error = if tried.borrow_mut().insert(i) {
            "見つかりません。入れ終わっているか、確かめてください"
        } else {
            ""
        };
        join(&weak, i, link, error);
    });
    let weak = window.as_weak();
    data.on_put_key(move |i, key| {
        join(&weak, i, AiLink::Key, if key == "x" { "このキーでは、つながりません" } else { "" });
    });
    let weak = window.as_weak();
    data.on_drop_key(move |i| {
        let window = weak.unwrap();
        let data = window.global::<AiData>();
        set_link(&data, i, AiLink::None);
        if data.get_chosen() == i {
            data.set_chosen(-1);
        }
    });
}

pub fn wire(window: &AppWindow) {
    ai(window);
    opening(window);
    ratio(window);
    backup(window);
}

/// 見本では、ファイルを選ぶ窓を出さず、使えるファイルと違うファイルを交互に選んだことにする
fn backup(window: &AppWindow) {
    fn add(window: &AppWindow, made: &str, auto: bool) {
        let data = window.global::<BackupData>();
        let rows = data.get_backups();
        let rows = rows.as_any().downcast_ref::<VecModel<Backup>>().expect("バックアップの記録");
        rows.insert(0, Backup { made: made.into(), auto });
        data.set_error("".into());
    }
    let data = window.global::<BackupData>();
    data.set_made("2027-07-30 18:26".into());
    data.set_now(Glance { years: "2027年".into(), count: "0件".into(), last: "なし".into() });
    let last = "2027-07-28 ガス代".into();
    data.set_then(Glance { years: "2026年〜2027年".into(), count: "312件".into(), last });
    let weak = window.as_weak();
    data.on_save(move || add(&weak.unwrap(), "2027-07-31 10:20", false));
    let (weak, wrong) = (window.as_weak(), std::cell::Cell::new(false));
    data.on_choose_file(move || {
        let window = weak.unwrap();
        let data = window.global::<BackupData>();
        let bad = wrong.replace(!wrong.get());
        data.set_error(if bad { "このソフトのバックアップではないか、壊れています" } else { "" }.into());
        data.set_asking(!bad);
    });
    let weak = window.as_weak();
    data.on_restore(move || add(&weak.unwrap(), "2027-07-31 10:21", true));
}

/// 家事按分。割合は年ごとに持つ。締められるのは2027年だけ
fn ratio(window: &AppWindow) {
    let data = window.global::<RatioData>();
    let accounts = window.global::<AccountData>().get_accounts();
    let row = |name: &str, percent: &str| Ratio {
        account: accounts.iter().position(|a| a.name == name).map_or(-1, |i| i as i32),
        percent: percent.into(),
    };
    let rows = |rent| ModelRc::new(VecModel::from(vec![row("地代家賃", rent), row("水道光熱費", "35")]));
    let years = [(2028, rows("40")), (2027, rows("35"))];
    let names: Vec<slint::SharedString> = years.iter().map(|y| format!("{}年", y.0).into()).collect();
    data.set_years(ModelRc::from(names.as_slice()));
    let weak = window.as_weak();
    data.on_pick(move |i| {
        let window = weak.unwrap();
        let (data, seen) = (window.global::<RatioData>(), window.global::<YearData>());
        let (year, rows) = years[i as usize].clone();
        data.set_at(i);
        data.set_year(year);
        data.set_rows(rows);
        // 締めたかどうかは、見ている年のほかに、まだ締めていない年の番号から分かる
        data.set_closed(
            year == 2027 && if seen.get_year() == 2027 { seen.get_closed() } else { seen.get_behind() == 0 },
        );
    });
    let weak = window.as_weak();
    data.on_start(move |year| weak.unwrap().global::<RatioData>().invoke_pick(2028 - year));
    data.invoke_start(window.global::<YearData>().get_year());
    let weak = window.as_weak();
    let change = move |account: i32, percent: Option<slint::SharedString>| {
        let rows = weak.unwrap().global::<RatioData>().get_rows();
        let list = rows.as_any().downcast_ref::<VecModel<Ratio>>().expect("家事按分の一覧");
        let at = list.iter().position(|r| r.account == account);
        match (at, percent) {
            (None, None) if account >= 0 => list.push(Ratio { account, percent: "".into() }),
            (Some(i), Some(p)) if p.is_empty() || p == "100" => drop(list.remove(i)),
            (Some(i), Some(percent)) => list.set_row_data(i, Ratio { account, percent }),
            _ => {}
        }
    };
    let add = change.clone();
    data.on_add(move |account| add(account, None));
    data.on_set(move |account, percent| change(account, Some(percent)));
}

/// 開始残高。年を変えると金額を空にし、元の年に戻すと元の金額に戻す
fn opening(window: &AppWindow) {
    let data = window.global::<OpeningData>();
    let keep = |data: &OpeningData| (data.get_year(), data.get_rows().iter().collect::<Vec<Leg>>());
    let saved = std::rc::Rc::new(std::cell::RefCell::new(keep(&data)));
    fn put(window: &AppWindow, year: i32, rows: Vec<Leg>, dirty: bool) {
        let data = window.global::<OpeningData>();
        let accounts = window.global::<AccountData>().get_accounts();
        // 分類の 3 は負債
        let debt = |l: &Leg| accounts.row_data(l.account as usize).is_some_and(|a| a.kind == 3);
        let sum: i64 = rows.iter().map(|l| parse(&l.amount).unwrap_or(0) * if debt(l) { -1 } else { 1 }).sum();
        let blank = rows.iter().all(|l| l.amount.is_empty());
        data.set_capital(if blank { "".into() } else { format!("{}円", yen(sum)).into() });
        data.set_year(year);
        data.set_at(2027 - year);
        data.set_rows(ModelRc::new(VecModel::from(rows)));
        data.set_dirty(dirty);
    }
    let (weak, s) = (window.as_weak(), saved.clone());
    data.on_pick(move |i| {
        let year = 2027 - i;
        let (window, (old, rows)) = (weak.unwrap(), s.borrow().clone());
        if window.global::<OpeningData>().get_year() == year {
        } else if year == old {
            put(&window, old, rows, false);
        } else {
            let rows = rows.into_iter().map(|l| Leg { amount: "".into(), ..l }).collect();
            put(&window, year, rows, true);
        }
    });
    let (weak, s) = (window.as_weak(), saved.clone());
    data.on_cancel(move || {
        let (old, rows) = s.borrow().clone();
        put(&weak.unwrap(), old, rows, false);
    });
    let weak = window.as_weak();
    data.on_type(move |i, text| {
        let window = weak.unwrap();
        let (year, mut rows) = keep(&window.global::<OpeningData>());
        rows[i as usize].amount = text;
        let model = window.global::<OpeningData>().get_rows();
        put(&window, year, rows.clone(), true);
        // 打っている欄が作り直されないように、同じ並びのまま中身だけを変える
        model.set_row_data(i as usize, rows[i as usize].clone());
        window.global::<OpeningData>().set_rows(model);
    });
    let weak = window.as_weak();
    data.on_add(move |account| {
        let window = weak.unwrap();
        let (year, mut rows) = keep(&window.global::<OpeningData>());
        if rows.iter().all(|l| l.account != account) {
            rows.push(Leg { account, amount: "".into() });
            let dirty = window.global::<OpeningData>().get_dirty();
            put(&window, year, rows, dirty);
        }
    });
    let weak = window.as_weak();
    data.on_save(move || {
        let window = weak.unwrap();
        let now = keep(&window.global::<OpeningData>());
        put(&window, now.0, now.1.clone(), false);
        *saved.borrow_mut() = now;
    });
}
