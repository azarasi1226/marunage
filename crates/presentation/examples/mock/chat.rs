//! チャットの見本。決まった返事を、少しずつ出す
use super::review::{State, put};
use presentation::ui::*;
use slint::{ComponentHandle, Model, ModelRc, Timer, VecModel};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

thread_local! {
    /// チャットの中身。並びは ChatData.chats と同じ
    static CHATS: Rc<RefCell<Vec<Rc<VecModel<Message>>>>> = Rc::default();
}

/// 開いていないほうの年のチャット
#[derive(Default)]
pub struct Talks {
    chats: Rc<VecModel<Chat>>,
    logs: Vec<Rc<VecModel<Message>>>,
    open: Option<i32>,
    asking: slint::SharedString,
}

/// 年を切り替える。`other` と入れ替える
pub fn turn(window: &AppWindow, other: &mut Talks) {
    let data = window.global::<ChatData>();
    data.invoke_stop();
    let open = Some(data.get_chat()).filter(|i| *i >= 0);
    let next = std::mem::take(other);
    let chats = data.get_chats();
    let chats = chats.as_any().downcast_ref::<VecModel<Chat>>().expect("チャットの一覧");
    other.chats = Rc::new(VecModel::from_iter(chats.iter()));
    other.logs = CHATS.with(|c| c.replace(next.logs));
    (other.open, other.asking) = (open, data.get_asking());
    chats.set_vec(next.chats.iter().collect::<Vec<_>>());
    data.set_asking(next.asking);
    match next.open {
        Some(i) => data.invoke_open(i),
        None => data.invoke_start_new(),
    }
}

/// 決まった返事を、少しずつ出す
pub fn wire(window: &AppWindow, gas: i32, card: i32) {
    let data = window.global::<ChatData>();
    let me = |text: &str| Message { kind: 0, text: text.into(), ..Default::default() };
    let answer = |text: &str| Message { kind: 1, text: text.into(), ..Default::default() };
    let step =
        |text: &str, detail: &str| Message { kind: 2, text: text.into(), detail: detail.into(), ..Default::default() };
    let link = |set: i32| Message { kind: 3, set, ..Default::default() };
    let logs = [
        vec![
            me("1〜12月のガス代を入れて"),
            step("明細を検索", "「ガス」 2027年  12件"),
            step("過去の仕訳を確認", "去年は水道光熱費 / 普通預金"),
            step("下書きを作成", "12件  58,820円"),
            answer("1〜12月のガス代を、12件の下書きにしました。科目は去年と同じ水道光熱費です。"),
            link(gas),
        ],
        vec![
            me("カード明細を仕分けて"),
            step("明細を読む", "card_2027.csv  84件"),
            step("過去の仕訳を確認", "同じ店の科目を調べる"),
            step("下書きを作成", "92件"),
            answer("カード明細を下書きにしました。科目が分からないものなど、10件は確認してください。"),
            link(card),
        ],
        vec![
            me("今年の経費はいくら?"),
            step("帳簿を集計", "2027年の経費"),
            answer("327,700円です。一番多いのは地代家賃の168,000円です。"),
        ],
    ];
    let ids = Cell::new(0);
    let chat = move |title: &str, day: &str| Chat {
        id: ids.replace(ids.get() + 1) + 1,
        title: title.into(),
        day: day.into(),
        ..Default::default()
    };
    let chats = Rc::new(VecModel::from(vec![
        chat("1〜12月のガス代", "1/10"),
        chat("カード明細の仕分け", "1/10"),
        chat("今年の経費", "1/8"),
    ]));
    let saved = logs.map(|l| Rc::new(VecModel::from(l))).to_vec();
    let logs = CHATS.with(Rc::clone);
    *logs.borrow_mut() = saved;
    data.set_chats(chats.clone().into());
    let (weak, l) = (window.as_weak(), logs.clone());
    data.on_open(move |i| {
        let window = weak.unwrap();
        let data = window.global::<ChatData>();
        data.invoke_stop();
        data.set_chat(i);
        data.set_messages(l.borrow()[i as usize].clone().into());
        data.set_title(data.get_chats().row_data(i as usize).unwrap().title);
        data.set_listing(false);
    });
    let timer = Rc::new(Timer::default());

    let (weak, t) = (window.as_weak(), timer.clone());
    data.on_send(move |text| {
        let window = weak.unwrap();
        let data = window.global::<ChatData>();
        // 最初に送ったときに、履歴に載せる
        if data.get_chat() < 0 {
            chats.insert(0, chat(&text, "1/10"));
            logs.borrow_mut().insert(0, Rc::new(VecModel::default()));
            data.invoke_open(0);
        }
        data.set_listing(false);
        let rows = logs.borrow()[data.get_chat() as usize].clone();
        rows.push(Message { kind: 0, text, ..Default::default() });
        data.set_working(true);
        let answer: Vec<char> = "これはモックなので、決まった返事だけを出しています。本物では、ここにAIが調べた結果が出て、下書きができると確認するボタンが付きます。".chars().collect();
        let (weak, rows, tick) = (weak.clone(), rows.clone(), RefCell::new(0usize));
        t.start(slint::TimerMode::Repeated, Duration::from_millis(40), move || {
            *tick.borrow_mut() += 1;
            let step = |text: &str, detail: &str| rows.push(Message { kind: 2, text: text.into(), detail: detail.into(), ..Default::default() });
            match *tick.borrow() {
                20 => step("明細を検索", "見本の動き"),
                45 => step("過去の仕訳を確認", "見本の動き"),
                70 => rows.push(Message { kind: 1, ..Default::default() }),
                n if n > 70 => {
                    let shown = ((n - 70) * 2).min(answer.len());
                    let text: String = answer[..shown].iter().collect();
                    rows.set_row_data(rows.row_count() - 1, Message { kind: 1, text: text.into(), ..Default::default() });
                    if shown == answer.len() {
                        weak.unwrap().global::<ChatData>().invoke_stop();
                    }
                }
                _ => {}
            }
        });
    });
    let (weak, t) = (window.as_weak(), timer);
    data.on_stop(move || {
        t.stop();
        weak.unwrap().global::<ChatData>().set_working(false);
    });
    let weak = window.as_weak();
    data.on_start_new(move || {
        let window = weak.unwrap();
        let data = window.global::<ChatData>();
        data.invoke_stop();
        data.set_chat(-1);
        data.set_title("".into());
        data.set_messages(ModelRc::default());
        data.set_listing(false);
    });
    let weak = window.as_weak();
    data.on_remove(move |id| {
        let window = weak.unwrap();
        let data = window.global::<ChatData>();
        let chats = data.get_chats();
        let chats = chats.as_any().downcast_ref::<VecModel<Chat>>().expect("チャットの一覧");
        let at = chats.iter().position(|c| c.id == id).expect("消すチャット");
        chats.remove(at);
        CHATS.with(|c| c.borrow_mut().remove(at));
        let open = data.get_chat();
        if open == at as i32 {
            data.invoke_start_new();
            data.set_listing(chats.row_count() > 0);
        } else if open > at as i32 {
            data.set_chat(open - 1);
        }
    });
    let weak = window.as_weak();
    data.on_rename(move |title| {
        let window = weak.unwrap();
        let data = window.global::<ChatData>();
        let (chats, i) = (data.get_chats(), data.get_chat() as usize);
        chats.set_row_data(i, Chat { title: title.clone(), ..chats.row_data(i).unwrap() });
        data.set_title(title);
    });
    data.invoke_open(0);
}

/// チャットに出す、作った下書きの残り
pub fn show_waiting(window: &AppWindow, state: &State) {
    let data = window.global::<ChatData>();
    let logs = CHATS.with(Rc::clone);
    for (i, rows) in logs.borrow().iter().enumerate() {
        for (n, mut m) in rows.iter().enumerate().filter(|(_, m)| m.kind == 3) {
            let order = state.orders.iter().find(|o| m.set == o.id);
            m.waiting = order.map_or(0, |o| o.drafts.len() as i32);
            m.text = order.map_or(m.text, |o| o.title.as_str().into());
            if let Some(mut c) = data.get_chats().row_data(i) {
                c.waiting = m.waiting;
                put(&data.get_chats(), i, c);
            }
            put(&rows.clone().into(), n, m);
        }
    }
}
