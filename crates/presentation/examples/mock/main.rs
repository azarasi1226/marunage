//! 画面のモック。データは架空で、帳簿は開かない。
//! 引数で最初の画面を選べる: mock.exe 画面 タブ チャット(0/1) 入力欄(0/1) 選んだ行 明るい配色(0/1) 依頼 AI(0/1/2) 損益の見本(0/1/2) 年(0=2027 1=2028) 片付いた見本(0/1)
//! 数字でない引数は scene.rs
//! AIは 0=なし 1=あり 2=なしで下書きが残っている
#![cfg_attr(windows, windows_subsystem = "windows")]
use presentation::ui::*;
use review::{Review, State};
use slint::{ComponentHandle, Model, ModelRc, VecModel};

mod accounts;
mod books;
mod chat;
mod journal;
mod live;
mod mistake;
mod print;
mod record;
mod review;
mod scene;
mod settings;
mod source;
mod split;
mod year;

fn main() -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
    let args: Vec<i32> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let arg = |i: usize, default| args.get(i).copied().unwrap_or(default);
    let pages = [Page::Review, Page::Journal, Page::Mistakes, Page::Books, Page::Source, Page::Settings, Page::Closing];
    window.set_page(pages[arg(0, 0) as usize]);
    window.set_tab(arg(1, 0));
    window.set_chat(arg(2, 1) == 1);
    let journal = window.global::<JournalData>();
    journal.set_adding(arg(3, 0) == 1);
    journal.set_selected(arg(4, -1));
    window.set_theme(arg(5, 0));
    window.global::<Data>().set_complete(true);

    accounts::fill(&window);
    books::fill(&window);
    record::fill(&window);
    mistake::fill(&window);
    settings::fill(&window);
    source::fill(&window);
    year::fill(&window);

    let mut state = State::default();
    state.add("カード明細", "Claude  1/10 10:15", review::card());
    state.add("ガス代 1〜12月", "Claude  1/10 10:32", review::gas());
    state.add("仕訳の見直し", "Claude  1/10 10:40", review::fixes());
    state.current = arg(6, 0) as usize;
    let shown = |word: &str| std::env::args().any(|a| a == word);
    if shown("special") {
        state.add("カード明細", "Claude  1/10 10:15", review::special());
        state.orders.swap_remove(0);
    }
    if shown("twins") {
        state.add("カード明細", "Claude  1/10 10:15", review::twins());
        state.orders.swap_remove(0);
    }
    if shown("pile") {
        state.add("カード明細", "Claude  1/10 10:15", review::pile());
        state.orders.swap_remove(0);
    }
    if shown("rare") {
        state.add("領収書 4枚", "Claude  1/10 10:15", review::rare());
        state.orders.swap_remove(0);
    }
    if shown("papers") {
        state.add("領収書 5枚", "Claude  1/10 10:15", review::papers());
        state.orders.swap_remove(0);
    }
    if shown("many") {
        for title in ["6月分の電気代", "駐車場の科目", "水道代 1〜6月", "みほん銀行", "領収書 12枚", "7月の売上"]
        {
            state.add(title, "Claude  1/10 11:20", review::gas());
        }
    }
    chat::wire(&window, state.orders[1].id);
    if arg(7, 1) != 1 {
        window.global::<AiData>().set_chosen(-1);
    }
    if arg(7, 1) == 0 {
        without_ai(&window, &mut state);
    }
    let review = Review::new(&window, state);
    review.draw();

    review::wire(&window, &review);
    source::wire(&window, &review);
    settings::wire(&window);
    presentation::amount::wire(&window);
    presentation::split::wire(&window);
    let (named, used, all) = (review.clone(), review.clone(), review.clone());
    accounts::wire(
        &window,
        // 承認待ちの科目は名前で持っているので、一緒に直す
        move |old, new| {
            named.act(&|s| {
                s.orders.iter_mut().flat_map(|o| &mut o.drafts).for_each(|d| d.rename(old, new));
                String::new()
            });
        },
        move |name| used.state.borrow().orders.iter().flat_map(|o| &o.drafts).any(|d| d.uses(name)),
    );
    let turn = journal::wire(&window, arg(4, -1));
    year::wire(&window, &review, turn);
    mistake::wire(&window, &review);
    mistake::half_year(&window);
    print::wire(&window);
    books::plain(&window, arg(8, 0));
    if arg(9, 0) == 1 {
        window.global::<YearData>().invoke_switch_year(2028);
    }

    if arg(10, 0) == 1 {
        tidy(&window, &all);
    }

    scene::play(&window);
    let _keep = live::keep_screen(&window);
    window.run()
}

/// 残っている仕事がなく、年を締めるだけの人
fn tidy(window: &AppWindow, review: &Review) {
    review.state.borrow_mut().orders.clear();
    review.draw();
    let (source, mistakes) = (window.global::<SourceData>(), window.global::<MistakeData>());
    source.set_files(ModelRc::default());
    source.set_papers(ModelRc::default());
    source.set_left(0);
    mistakes.set_rules(ModelRc::default());
    mistakes.set_typos(ModelRc::default());
    mistakes.set_doubles(ModelRc::default());
    mistakes.set_missing(0);
    window.global::<YearData>().set_stock_missing(false);
}

/// AIを一度も使っていない人。下書きは、手で帳簿に入れたことにする
fn without_ai(window: &AppWindow, state: &mut State) {
    state.done.extend(state.orders.drain(..).flat_map(|o| o.drafts).filter(|d| d.need != Need::Amount));
    let source = window.global::<SourceData>();
    source.set_files(ModelRc::new(VecModel::from_iter(source.get_files().iter().take(1))));
    let chat = window.global::<ChatData>();
    chat.get_chats().as_any().downcast_ref::<VecModel<Chat>>().expect("チャットの一覧").clear();
    chat.invoke_start_new();
    if window.get_page() == Page::Review {
        window.set_page(Page::Journal);
    }
}
