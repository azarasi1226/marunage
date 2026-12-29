//! 借方と貸方の、科目と金額の入力。
use super::App;
use super::ui::{AppWindow, Leg, SplitData};
use application::{LineInput, Side, read_yen};
use slint::{ComponentHandle, Model, ModelRc, VecModel};

/// 入力欄に、借方と貸方を入れる。まだ書き換えていないことにする
pub fn put(window: &AppWindow, debits: ModelRc<Leg>, credits: ModelRc<Leg>) {
    let data = window.global::<SplitData>();
    data.set_debits(debits);
    data.set_credits(credits);
    data.set_gap("".into());
    data.set_dirty(false);
    data.set_amount_first(false);
}

/// 入力欄にある明細
pub(crate) fn lines(app: &App, window: &AppWindow) -> Vec<LineInput> {
    let data = window.global::<SplitData>();
    let line = |side| move |l: Leg| LineInput { side, account_id: app.account_id(l.account), amount: l.amount.into() };
    let debits = data.get_debits().iter().map(line(Side::Debit)).collect::<Vec<_>>();
    debits.into_iter().chain(data.get_credits().iter().map(line(Side::Credit))).collect()
}

/// ほかで使っている間、よけておく入力
pub struct Kept {
    legs: [ModelRc<Leg>; 2],
    gap: slint::SharedString,
    dirty: bool,
    amount_first: bool,
}

pub fn keep(window: &AppWindow) -> Kept {
    let data = window.global::<SplitData>();
    Kept {
        legs: [data.get_debits(), data.get_credits()],
        gap: data.get_gap(),
        dirty: data.get_dirty(),
        amount_first: data.get_amount_first(),
    }
}

pub fn give_back(window: &AppWindow, kept: Kept) {
    let [debits, credits] = kept.legs;
    put(window, debits, credits);
    let data = window.global::<SplitData>();
    data.set_gap(kept.gap);
    data.set_dirty(kept.dirty);
    data.set_amount_first(kept.amount_first);
}

/// 科目と金額の入力。借方と貸方が1つずつの間は、片方に入れた金額をもう片方にも入れる
pub fn wire(window: &AppWindow) {
    fn sides(data: &SplitData) -> [ModelRc<Leg>; 2] {
        [data.get_debits(), data.get_credits()]
    }
    /// 借方の合計 - 貸方の合計
    fn gap(data: &SplitData) -> i64 {
        let [debit, credit] = sides(data).map(|s| s.iter().filter_map(|l| read_yen(&l.amount)).sum::<i64>());
        debit - credit
    }
    fn refresh(data: &SplitData) {
        let text = match gap(data) {
            0 => String::new(),
            n => format!("{}が{}円多い", if n > 0 { "借方" } else { "貸方" }, super::yen(n.abs())),
        };
        data.set_gap(text.into());
        data.set_dirty(true);
    }
    fn set(data: &SplitData, side: i32, legs: Vec<Leg>) {
        let legs = ModelRc::new(VecModel::from(legs));
        if side == 0 {
            data.set_debits(legs)
        } else {
            data.set_credits(legs)
        }
        refresh(data);
    }
    let data = window.global::<SplitData>();
    let weak = window.as_weak();
    data.on_type_amount(move |side, i, text| {
        let window = weak.unwrap();
        let data = window.global::<SplitData>();
        let sides = sides(&data);
        let put = |side: usize, i: usize| {
            let leg = Leg { amount: text.clone(), ..sides[side].row_data(i).unwrap() };
            sides[side].set_row_data(i, leg);
        };
        put(side as usize, i as usize);
        if sides.iter().all(|s| s.row_count() == 1) {
            put(1 - side as usize, 0);
        }
        refresh(&data);
    });
    let weak = window.as_weak();
    data.on_add_leg(move |side| {
        let window = weak.unwrap();
        let data = window.global::<SplitData>();
        let lack = if side == 0 { -gap(&data) } else { gap(&data) };
        let mut list: Vec<_> = sides(&data)[side as usize].iter().collect();
        // 足りない分があれば、入れておく
        list.push(Leg { account: -1, amount: if lack > 0 { super::yen(lack) } else { "".into() } });
        set(&data, side, list);
    });
    let weak = window.as_weak();
    data.on_remove_leg(move |side, i| {
        let window = weak.unwrap();
        let data = window.global::<SplitData>();
        let mut list: Vec<_> = sides(&data)[side as usize].iter().collect();
        list.remove(i as usize);
        set(&data, side, list);
    });
}
