//! 設定の見本。開始残高、家事按分、AI、バックアップ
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
    opening.set_year(2026);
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
}
