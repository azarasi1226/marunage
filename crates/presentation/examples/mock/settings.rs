//! 設定の見本。開始残高、家事按分、AI、バックアップ
use super::split::{parse, yen};
use presentation::ui::*;
use slint::{ComponentHandle, Model, ModelRc, Timer, VecModel};
use std::time::Duration;

pub fn fill(window: &AppWindow) {
    window.global::<AiData>().set_claude(true);
    let accounts = window.global::<AccountData>().get_accounts();
    let find = |name: &str| accounts.iter().position(|a| a.name == name).map_or(-1, |i| i as i32);
    let leg = |name: &str, amount: &str| Leg { account: find(name), amount: amount.into() };
    let opening = window.global::<OpeningData>();
    opening.set_rows(ModelRc::new(VecModel::from(vec![
        leg("普通預金", "500,000"),
        leg("車両運搬具", "200,000"),
        leg("未払金", "30,000"),
    ])));
    opening.set_year(2027);
    let years: Vec<slint::SharedString> = (2021..=2027).rev().map(|y| format!("{y}年").into()).collect();
    opening.set_years(ModelRc::from(years.as_slice()));
    opening.set_capital("670,000円".into());
    let ratio = |name: &str| Ratio { account: find(name), percent: "35".into() };
    let rows = vec![ratio("地代家賃"), ratio("水道光熱費")];
    window.global::<RatioData>().set_rows(ModelRc::new(VecModel::from(rows)));
    let saved = |made: &str, auto| Backup { made: made.into(), auto };
    let backup = window.global::<BackupData>();
    backup.set_backups(ModelRc::new(VecModel::from(vec![
        saved("2027-07-31 10:15", false),
        saved("2027-07-30", true),
        saved("2027-07-28", true),
    ])));
    backup.set_folder("C:\\Users\\user\\Documents\\まるなげ会計".into());
}

/// まだのAIを1つ見つけたことにする
pub fn wire(window: &AppWindow) {
    let weak = window.as_weak();
    window.global::<AiData>().on_find(move || {
        weak.unwrap().global::<AiData>().set_finding(true);
        let weak = weak.clone();
        Timer::single_shot(Duration::from_secs(1), move || {
            let window = weak.unwrap();
            let data = window.global::<AiData>();
            if data.get_claude() {
                data.set_codex(true)
            } else {
                data.set_claude(true)
            }
            data.set_finding(false);
        });
    });
    opening(window);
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
