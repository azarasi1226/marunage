//! 画面(Slint)。入力を渡して機能を呼び、返ってきたものを表示するだけ。
//! 決まりや計算をここに書かない。
use application::{Account, EntryInput, EntryView, Ledger, LineInput, Result, Side, format_yen};
use slint::{ModelRc, SharedString, VecModel};
use std::{cell::RefCell, rc::Rc};

slint::include_modules!();

/// 試作なので年度は固定。年度の切り替えはあとで作る
const YEAR: u16 = 2026;

struct Screen {
    ledger: Ledger,
    accounts: Vec<Account>,
    /// 直している仕訳の番号と版
    editing: Option<(i64, i64)>,
}

/// 画面を開き、閉じられるまで動かす
pub fn run(ledger: Ledger) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let window = AppWindow::new()?;
    let accounts = ledger.accounts()?;
    window.set_accounts(list(accounts.iter().map(|a| SharedString::from(&a.name))));
    clear(&window);
    let screen = Rc::new(RefCell::new(Screen { ledger, accounts, editing: None }));
    refresh(&window, &screen.borrow());

    // 画面の操作と機能を1対1でつなぐ
    let on = |action: fn(&AppWindow, &mut Screen, i64, i64) -> Result<String>| {
        let (window, screen) = (window.as_weak(), screen.clone());
        move |no: i32, rev: i32| {
            let window = window.unwrap();
            let mut screen = screen.borrow_mut();
            let result = action(&window, &mut screen, no.into(), rev.into());
            window.set_failed(result.is_err());
            window.set_message(result.unwrap_or_else(|e| e.to_string()).into());
            window.set_editing(screen.editing.map_or(0, |(no, _)| no as i32));
            refresh(&window, &screen);
        }
    };
    let (f, g, h, i, j) = (on(save), on(edit), on(cancel), on(remove), on(history));
    window.on_save(move || f(0, 0));
    window.on_edit(move |no| g(no, 0));
    window.on_cancel(move || h(0, 0));
    window.on_remove(move |e| i(e.no, e.rev));
    window.on_show_history(move |no| j(no, 0));
    window.run()?;
    Ok(())
}

fn save(w: &AppWindow, s: &mut Screen, _: i64, _: i64) -> Result<String> {
    let form = w.get_form();
    let line = |side, index: i32| LineInput {
        side,
        account_id: usize::try_from(index).ok().and_then(|i| s.accounts.get(i)).map_or(0, |a| a.id),
        amount: form.amount.to_string(),
    };
    let input = EntryInput {
        date: form.date.to_string(),
        summary: form.summary.to_string(),
        partner: form.partner.to_string(),
        lines: vec![line(Side::Debit, form.debit), line(Side::Credit, form.credit)],
    };
    let message = match s.editing {
        Some((no, rev)) => {
            s.ledger.revise(no, rev, YEAR, &input, "")?;
            format!("No.{no} を変更しました")
        }
        None => format!("No.{} を登録しました", s.ledger.register(YEAR, &input)?),
    };
    s.editing = None;
    clear(w);
    Ok(message)
}

fn edit(w: &AppWindow, s: &mut Screen, no: i64, _: i64) -> Result<String> {
    let Some(e) = s.ledger.history(no)?.pop() else { return Ok(String::new()) };
    if e.lines.len() != 2 {
        return Ok("3行以上の仕訳は、この試作では直せません".into());
    }
    let index = |side| {
        let id = e.lines.iter().find(|l| l.side == side).map(|l| l.account_id);
        s.accounts.iter().position(|a| Some(a.id) == id).map_or(-1, |i| i as i32)
    };
    w.set_form(Form {
        date: (&e.date).into(),
        summary: (&e.summary).into(),
        partner: (&e.partner).into(),
        debit: index(Side::Debit),
        credit: index(Side::Credit),
        amount: e.total().to_string().into(),
    });
    s.editing = Some((e.no, e.rev));
    Ok(String::new())
}

fn cancel(w: &AppWindow, s: &mut Screen, _: i64, _: i64) -> Result<String> {
    s.editing = None;
    clear(w);
    Ok(String::new())
}

fn remove(_: &AppWindow, s: &mut Screen, no: i64, rev: i64) -> Result<String> {
    s.ledger.remove(no, rev, "")?;
    Ok(format!("No.{no} を削除しました。履歴には残っています"))
}

fn history(w: &AppWindow, s: &mut Screen, no: i64, _: i64) -> Result<String> {
    let rows = s.ledger.history(no)?;
    w.set_history(list(rows.iter().map(|e| SharedString::from(history_line(e)))));
    Ok(String::new())
}

fn history_line(e: &EntryView) -> String {
    let head = format!("No.{} {}版 {}  {}", e.no, e.rev, e.action.label(), e.recorded_at);
    if e.lines.is_empty() {
        return head;
    }
    format!("{head}  {} {}  {}  {}", e.date, e.summary, e.accounts_label(), format_yen(e.total()))
}

fn clear(w: &AppWindow) {
    w.set_form(Form { debit: 0, credit: 0, ..Default::default() });
}

fn refresh(w: &AppWindow, s: &Screen) {
    match s.ledger.entries(YEAR) {
        Ok(rows) => w.set_entries(list(rows.iter().rev().map(|e| EntryRow {
            no: e.no as i32,
            rev: e.rev as i32,
            date: (&e.date).into(),
            summary: (&e.summary).into(),
            partner: (&e.partner).into(),
            accounts: e.accounts_label().into(),
            amount: format_yen(e.total()).into(),
        }))),
        Err(e) => {
            w.set_failed(true);
            w.set_message(e.to_string().into());
        }
    }
}

fn list<T: Clone + 'static>(items: impl Iterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items.collect::<Vec<_>>()))
}
