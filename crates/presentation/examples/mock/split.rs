//! 科目と金額の入力欄
use presentation::ui::{AccountData, AppWindow, Leg, SplitData};
use slint::{ComponentHandle, Model, ModelRc, VecModel};

pub const UNKNOWN: &str = "科目が不明";

/// 借方と貸方。どちらも科目がいくつでもよく、合計は同じ
#[derive(Clone, PartialEq)]
pub struct Split {
    pub debits: Vec<(String, i64)>,
    pub credits: Vec<(String, i64)>,
}

impl Split {
    /// `外注工賃 50000 + 支払手数料 440 / 普通預金` を読む。金額を書かない科目は `total` になる
    pub fn new(text: &str, total: i64) -> Self {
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
    pub fn total(&self) -> i64 {
        self.debits.iter().map(|l| l.1).sum()
    }
    pub fn legs(&mut self) -> impl Iterator<Item = &mut (String, i64)> {
        self.debits.iter_mut().chain(&mut self.credits)
    }
    pub fn unknown(&self) -> bool {
        self.debits.iter().chain(&self.credits).any(|l| l.0 == UNKNOWN)
    }
    /// 1行で書く
    pub fn line(&self) -> String {
        let side = |legs: &[(String, i64)]| legs.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join(" + ");
        format!("{} / {}", side(&self.debits), side(&self.credits))
    }
}

/// `水道光熱費 / 普通預金` の中の科目の名前を直す
pub fn rename_in(line: &str, old: &str, new: &str) -> String {
    line.split(' ').map(|word| if word == old { new } else { word }).collect::<Vec<_>>().join(" ")
}

pub fn legs(window: &AppWindow, legs: &[(String, i64)]) -> ModelRc<Leg> {
    let account = |name: &str| {
        window
            .global::<AccountData>()
            .get_accounts()
            .iter()
            .position(|a| a.kind >= 0 && a.name == name)
            .map_or(-1, |i| i as i32)
    };
    let amount = |n| if n == 0 { "".into() } else { yen(n).into() };
    ModelRc::new(VecModel::from_iter(legs.iter().map(|l| Leg { account: account(&l.0), amount: amount(l.1) })))
}

pub fn show_split(window: &AppWindow, split: &Split) {
    let data = window.global::<SplitData>();
    data.set_debits(legs(window, &split.debits));
    data.set_credits(legs(window, &split.credits));
    data.set_gap("".into());
}

/// 選んでいない科目か、空の金額があるか
pub fn lacks_legs(window: &AppWindow) -> bool {
    let data = window.global::<SplitData>();
    let lacks = |legs: ModelRc<Leg>| legs.iter().any(|l| l.account < 0 || l.amount.is_empty());
    lacks(data.get_debits()) || lacks(data.get_credits())
}

pub fn read_split(window: &AppWindow) -> Result<Split, &'static str> {
    let data = window.global::<SplitData>();
    let side = |legs: ModelRc<Leg>| -> Option<Vec<_>> {
        let name = |i: i32| match window.global::<AccountData>().get_accounts().row_data(i as usize) {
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
pub fn month_day(text: &str) -> Option<(u8, u8)> {
    let (month, day) = text.trim().split_once('/')?;
    let date = (month.parse().ok()?, day.parse().ok()?);
    ((1..=12).contains(&date.0) && (1..=31).contains(&date.1)).then_some(date)
}

/// `5000` や `5,000円` を読む
pub fn parse(text: &str) -> Option<i64> {
    text.replace([',', '円'], "").trim().parse().ok().filter(|n| *n > 0)
}

pub fn yen(n: i64) -> String {
    application::format_yen(n).trim_end_matches('円').to_owned()
}
