//! 帳簿と決算書のPDF。紙面は `print/` のTypstのファイルに書き、ここでは文字にした中身を渡す。
use application::{
    BalanceForm, EntryNo, Error, FormPart, FormRow, LedgerAccount, LineView, Pages, Picture, Posting, Printer,
    Printout, ProfitForm, Result, Sheet, Side, format_yen,
};
use serde_json::{Value, json};
use std::path::Path;
use typeset::{arrange, failed};
use typst::{
    foundations::{Content, Label, Selector},
    introspection::Introspector,
    utils::PicoStr,
};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;
use typst_render::RenderOptions;

mod typeset;

/// 紙面で共通に使う見た目
const STYLE: &str = include_str!("print/style.typ");
const PROFIT_STATEMENT: &str = include_str!("print/profit_statement.typ");
const BALANCE_SHEET: &str = include_str!("print/balance_sheet.typ");
const JOURNAL: &str = include_str!("print/journal.typ");
const LEDGER: &str = include_str!("print/ledger.typ");

pub struct PdfPrinter;

impl Printer for PdfPrinter {
    fn print(&self, printout: &Printout, sheets: &[Sheet]) -> Result<Box<dyn Pages>> {
        let data = json!({
            "year": printout.year,
            "from": printout.from(),
            "until": printout.until(),
            "made": printout.made_on(),
            "closed": printout.closed,
            "profit": profit(&printout.profit),
            "balance": balance(&printout.balance),
            "ledger": books(printout),
        });
        let layout = sheets.iter().map(|sheet| match sheet {
            Sheet::ProfitStatement => PROFIT_STATEMENT,
            Sheet::BalanceSheet => BALANCE_SHEET,
            Sheet::Journal => JOURNAL,
            Sheet::Ledger => LEDGER,
        });
        let layout: Vec<_> = [STYLE].into_iter().chain(layout).collect();
        let document = arrange(&layout.join("\n"), &data)?;
        // どの表も、この印から始まる
        let sheet = Label::new(PicoStr::intern("sheet")).ok_or_else(|| Error::Print("印がありません".into()))?;
        let titles = document.introspector().query(&Selector::Label(sheet));
        let page = |title: &Content| document.introspector().page(title.location()?);
        let starts = titles.iter().filter_map(page).map(|n| n.get() - 1).collect();
        Ok(Box::new(Sheets { document, starts }))
    }
}

struct Sheets {
    document: PagedDocument,
    starts: Vec<usize>,
}

impl Pages for Sheets {
    fn count(&self) -> usize {
        self.document.pages().len()
    }

    fn starts(&self) -> &[usize] {
        &self.starts
    }

    fn picture(&self, page: usize, height: u32) -> Option<Picture> {
        let page = self.document.pages().get(page)?;
        let scale = f64::from(height.clamp(1, 4000)) / page.frame.height().to_pt();
        let options = RenderOptions { pixel_per_pt: scale.into(), ..Default::default() };
        let map = typst_render::render(page, &options);
        Some(Picture { width: map.width(), height: map.height(), pixels: map.take() })
    }

    fn save(&self, path: &Path) -> Result<()> {
        // 読み上げ用の印は、仕訳が多いとファイルを何倍にもするので付けない
        let options = PdfOptions { tagged: false, ..Default::default() };
        let pdf = typst_pdf::pdf(&self.document, &options).map_err(|e| failed(&e[0]))?;
        std::fs::write(path, pdf).map_err(|e| Error::Print(e.to_string()))
    }
}

fn yen(n: i64) -> String {
    format_yen(n).trim_end_matches('円').into()
}

/// 0円は空ける
fn amount(n: i64) -> String {
    if n == 0 { String::new() } else { yen(n) }
}

/// 月と日
fn month_day(date: &str) -> [&str; 2] {
    match date.split('-').collect::<Vec<_>>()[..] {
        [_, m, d] => [m, d].map(|s| s.trim_start_matches('0')),
        _ => [date, ""],
    }
}

fn part(p: &FormPart) -> Value {
    let row = |r: &FormRow| json!([r.name, amount(r.opening), amount(r.amount)]);
    let rows: Vec<_> = p.rows.iter().map(row).collect();
    json!({"opening": amount(p.opening), "amount": amount(p.amount), "rows": rows})
}

fn profit(f: &ProfitForm) -> Value {
    json!({
        "sales": yen(f.sales),
        "goods": part(&f.goods),
        "costs": part(&f.costs),
        "back": amount(f.reserve.0),
        "family": amount(f.family),
        "reserve": amount(f.reserve.1),
        "gain": yen(f.gain),
        "months": f.months.map(|(sales, bought)| [amount(sales), amount(bought)]),
        "home": amount(f.home),
        "other": amount(f.other),
        "bought": amount(f.months.iter().map(|m| m.1).sum()),
    })
}

fn balance(b: &BalanceForm) -> Value {
    json!({
        "assets": part(&b.assets),
        "debts": part(&b.debts),
        "capital": part(&b.capital),
        "left": [yen(b.assets.opening), yen(b.assets.amount)],
        // 左側と同じになる
        "right": [yen(b.debts.opening + b.capital.opening), yen(b.debts.amount + b.capital.amount)],
    })
}

fn number(no: Option<EntryNo>) -> String {
    no.map(|n| n.to_string()).unwrap_or_default()
}

/// 総勘定元帳の1つの科目。残高は、どちら側にあるかと、符号のない金額で書く
fn account(a: &LedgerAccount) -> Value {
    let balance = |n: i64| match (n, (a.side == Side::Debit) == (n > 0)) {
        (0, _) => ["", "0"].map(String::from),
        (_, true) => ["借".into(), yen(n.abs())],
        (_, false) => ["貸".into(), yen(n.abs())],
    };
    let row = |r: &Posting| {
        // 相手が2つ以上なら、決まりの言葉で「諸口」と書く
        let other = if r.others.len() > 1 { "諸口" } else { r.others.first().map_or("", |s| s) };
        let [side, left] = balance(r.balance);
        json!([month_day(&r.date), other, r.summary, number(r.no), amount(r.debit), amount(r.credit), side, left])
    };
    let rows: Vec<_> = a.rows.iter().map(row).collect();
    json!({
        "name": a.name,
        "rows": rows,
        "debit": yen(a.rows.iter().map(|r| r.debit).sum()),
        "credit": yen(a.rows.iter().map(|r| r.credit).sum()),
        "balance": balance(a.rows.last().map_or(0, |r| r.balance)),
    })
}

/// 仕訳帳と総勘定元帳
fn books(p: &Printout) -> Value {
    let sum =
        |side| -> i64 { p.journal.iter().flat_map(|r| &r.lines).filter(|l| l.side == side).map(|l| l.amount).sum() };
    let legs = |lines: &[LineView], side| -> Vec<_> {
        lines.iter().filter(|l| l.side == side).map(|l| json!([l.account_name, yen(l.amount)])).collect()
    };
    let journal: Vec<_> = p
        .journal
        .iter()
        .map(|r| {
            json!({
                "no": number(r.no),
                "date": month_day(&r.date),
                "summary": r.summary,
                "partner": r.partner,
                "debits": legs(&r.lines, Side::Debit),
                "credits": legs(&r.lines, Side::Credit),
            })
        })
        .collect();
    let accounts: Vec<_> = p.ledger.iter().map(account).collect();
    json!({
        "journal": journal,
        "debit": yen(sum(Side::Debit)),
        "credit": yen(sum(Side::Credit)),
        "accounts": accounts,
    })
}
