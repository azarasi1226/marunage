//! 明細と領収書の見本
use super::review::{ADD, Review, bank, card};
use presentation::ui::*;
use slint::{ComponentHandle, Model, ModelRc, Timer, VecModel};
use std::{rc::Rc, time::Duration};

pub fn fill(window: &AppWindow) {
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
    // 変更と削除は、明細ではなく帳簿から見つけた分
    let from_file = card().iter().flatten().filter(|d| d.kind == ADD && d.need != Need::Amount).count();
    let data = window.global::<SourceData>();
    data.set_papers(ModelRc::new(VecModel::from(vec![
        paper("IMG_0412.jpg", "見本文具店 コピー用紙", "1,030円", "12/10"),
        paper("IMG_0413.jpg", "見本タクシー 乗車料金", "1,740円", "12/18"),
    ])));
    data.set_files(ModelRc::new(VecModel::from(vec![
        file("bank_2027.csv", bank().iter().flatten().count(), FileState::Ready),
        file("card_2027.csv", from_file, FileState::Ready),
        file("card_2027 (1).csv", from_file, FileState::Same),
    ])));
    data.set_can_sort(true);
}

pub fn wire(window: &AppWindow, review: &Rc<Review>) {
    let (weak, review) = (window.as_weak(), review.clone());
    window.global::<SourceData>().on_sort_files(move || {
        weak.unwrap().global::<SourceData>().set_sorting(true);
        let (weak, r) = (weak.clone(), review.clone());
        Timer::single_shot(Duration::from_millis(1500), move || {
            let window = weak.unwrap();
            let data = window.global::<SourceData>();
            data.set_sorting(false);
            data.set_can_sort(false);
            let mut first = data.get_files().row_data(0).unwrap();
            first.state = FileState::Same;
            data.get_files().set_row_data(0, first);
            r.act(&|s| {
                s.add("銀行明細", "Claude  1/10 11:04", bank());
                s.current = s.orders.len() - 1;
                String::new()
            });
            window.set_page(Page::Review);
        });
    });
}
