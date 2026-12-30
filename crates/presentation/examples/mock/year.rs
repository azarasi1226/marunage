//! 年の切り替えと締めの見本。締められるのは2027年だけ
use super::{
    chat, mistake,
    review::{Review, State},
};
use presentation::ui::*;
use slint::{ComponentHandle, ModelRc};
use std::{
    cell::{Cell, RefCell},
    mem::swap,
    rc::Rc,
};

/// 締めたかどうかを画面に出す
fn show(window: &AppWindow, done: bool) {
    let data = window.global::<YearData>();
    let last = data.get_year() == 2027;
    data.set_closed(last && done);
    data.set_closable(last && !done);
    data.set_behind(if last || done { 0 } else { 2027 });
    data.set_late(true);
}

pub fn fill(window: &AppWindow) {
    let data = window.global::<YearData>();
    data.set_year(2027);
    data.set_oldest(2027);
    data.set_newest(2028);
    data.set_stock_missing(true);
    show(window, false);
}

/// 開いていないほうの年の、承認待ち、明細、ミスチェック
struct Other {
    state: State,
    files: ModelRc<File>,
    can_sort: bool,
    rules: ModelRc<Rule>,
    typos: ModelRc<Typo>,
    doubles: ModelRc<Double>,
    talks: chat::Talks,
}

/// `turn` は、仕訳と決算書をその年のものにする
pub fn wire(window: &AppWindow, review: &Rc<Review>, turn: impl Fn(i32) + 'static) {
    let data = window.global::<YearData>();
    let done = Rc::new(Cell::new(false));
    let set = |to: bool| {
        let (weak, done) = (window.as_weak(), done.clone());
        move || {
            done.set(to);
            show(&weak.unwrap(), to);
        }
    };
    let close = set(true);
    data.on_close_year(move |_| close());
    data.on_ask_reopen(set(false));
    let weak = window.as_weak();
    data.on_ask_close(move |year| {
        let window = weak.unwrap();
        window.global::<YearData>().invoke_switch_year(year);
        window.set_page(Page::Closing);
    });
    let weak = window.as_weak();
    let print = window.global::<PrintData>();
    print.on_ask_print(move || weak.unwrap().global::<PrintData>().set_printing(true));

    let other = RefCell::new(Other {
        state: State::default(),
        files: ModelRc::default(),
        can_sort: false,
        rules: mistake::next_year(),
        typos: ModelRc::default(),
        doubles: ModelRc::default(),
        talks: chat::Talks::default(),
    });
    let (weak, r) = (window.as_weak(), review.clone());
    data.on_switch_year(move |year| {
        let window = weak.unwrap();
        if window.global::<YearData>().get_year() == year {
            return;
        }
        window.global::<JournalData>().invoke_close();
        let (source, mistakes) = (window.global::<SourceData>(), window.global::<MistakeData>());
        let mut other = other.borrow_mut();
        chat::turn(&window, &mut other.talks);
        let now = Other {
            state: std::mem::take(&mut other.state),
            files: source.get_files(),
            can_sort: source.get_can_sort(),
            rules: mistakes.get_rules(),
            typos: mistakes.get_typos(),
            doubles: mistakes.get_doubles(),
            talks: std::mem::take(&mut other.talks),
        };
        let next = std::mem::replace(&mut *other, now);
        swap(&mut *r.state.borrow_mut(), &mut other.state);
        source.set_files(next.files);
        source.set_can_sort(next.can_sort);
        mistakes.set_rules(next.rules);
        mistakes.set_typos(next.typos);
        mistakes.set_doubles(next.doubles);
        turn(year);
        show(&window, done.get());
        r.draw();
    });
}
