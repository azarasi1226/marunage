//! 帳簿と決算書のPDF。紙面は `print/` のTypstのファイルに書き、ここでは文字にした中身を渡す。
use application::{
    Error, FormPart, Item, LineView, Pages, Picture, Printer, Printout, ProfitForm, Result, Section, Sheet, Side,
    format_yen,
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use typst::{
    Library, LibraryExt, World,
    diag::{FileError, FileResult, SourceDiagnostic},
    foundations::{Bytes, Content, Datetime, Dict, Duration, IntoValue, NativeElement},
    introspection::Introspector,
    model::HeadingElem,
    syntax::{FileId, Source},
    text::{Font, FontBook},
    utils::LazyHash,
};

use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;
use typst_render::RenderOptions;

/// 紙面で共通に使う見た目
const STYLE: &str = include_str!("print/style.typ");
const PROFIT_STATEMENT: &str = include_str!("print/profit_statement.typ");
const BALANCE_SHEET: &str = include_str!("print/balance_sheet.typ");
const JOURNAL: &str = include_str!("print/journal.typ");
const LEDGER: &str = include_str!("print/ledger.typ");

/// 使う書体。標準と太字の組で、先にあるものを使う。最後の1組はテスト用
const FONTS: [(&str, &str); 5] = [
    ("BIZ-UDGothicR.ttc", "BIZ-UDGothicB.ttc"),
    ("YuGothR.ttc", "YuGothB.ttc"),
    ("meiryo.ttc", "meiryob.ttc"),
    ("msgothic.ttc", "msgothic.ttc"),
    ("NotoSansCJK-Regular.ttc", "NotoSansCJK-Bold.ttc"),
];

pub struct PdfPrinter;

impl Printer for PdfPrinter {
    fn print(&self, printout: &Printout, sheets: &[Sheet]) -> Result<Box<dyn Pages>> {
        let data = json!({
            "year": printout.year,
            "made": printout.made.to_string().replace('-', "/"),
            "closed": printout.closed,
            "profit": profit(&printout.profit),
            "balance": balance_sheet(printout),
            "ledger": ledger(printout),
        });
        let layout = sheets.iter().map(|sheet| match sheet {
            Sheet::ProfitStatement => PROFIT_STATEMENT,
            Sheet::BalanceSheet => BALANCE_SHEET,
            Sheet::Journal => JOURNAL,
            Sheet::Ledger => LEDGER,
        });
        let layout: Vec<_> = [STYLE].into_iter().chain(layout).collect();
        let document = arrange(&layout.join("\n"), &data)?;
        // どの表も、見出しから始まる
        let titles = document.introspector().query(&HeadingElem::ELEM.select());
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

fn day(date: &str) -> String {
    let short = |s: &str| s.trim_start_matches('0').to_owned();
    match date.split('-').collect::<Vec<_>>()[..] {
        [_, m, d] => format!("{}/{}", short(m), short(d)),
        _ => date.into(),
    }
}

fn item(i: &Item) -> Value {
    // 用紙での名前。科目の名前と同じなら出さない
    let formal = i.line.as_deref().filter(|l| *l != i.name).unwrap_or_default();
    json!({"name": i.name, "formal": formal, "opening": yen(i.opening), "amount": yen(i.amount)})
}

fn part(name: &str, s: &Section) -> Value {
    let items: Vec<_> = s.items.iter().map(item).collect();
    json!({"name": name, "opening": yen(s.opening), "amount": yen(s.amount), "items": items})
}

fn profit(f: &ProfitForm) -> Value {
    let part = |p: &FormPart| {
        let rows: Vec<_> = p.rows.iter().map(|(name, n)| json!([name, amount(*n)])).collect();
        json!({"total": amount(p.total), "rows": rows})
    };
    // 使っていなければ載せない
    let rare = [("専従者給与", f.family), ("貸倒引当金", f.reserve)];
    let rare: Vec<_> = rare.iter().filter(|(_, n)| *n != 0).map(|(name, n)| json!([name, yen(*n)])).collect();
    json!({
        "sales": yen(f.sales),
        "goods": part(&f.goods),
        "costs": part(&f.costs),
        "rare": rare,
        "gain": yen(f.gain),
        "months": f.months.map(|(sales, bought)| [amount(sales), amount(bought)]),
        "home": amount(f.home),
        "other": amount(f.other),
        "bought": amount(f.months.iter().map(|m| m.1).sum()),
    })
}

fn balance_sheet(p: &Printout) -> Value {
    let (b, gain) = (&p.balance_sheet, p.profit.gain);
    let mut capital = part("資本の部", &b.capital);
    capital["amount"] = yen(b.capital.amount + gain).into();
    json!({
        "gain": yen(gain),
        "assets": part("資産の部", &b.assets),
        "debts": part("負債の部", &b.debts),
        "capital": capital,
        // 右側の合計。左側と同じになる
        "opening": yen(b.debts.opening + b.capital.opening),
        "amount": yen(b.debts.amount + b.capital.amount + gain),
    })
}

fn ledger(p: &Printout) -> Value {
    let no = |no: Option<i64>| no.map(|n| n.to_string()).unwrap_or_default();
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
                "no": no(r.no),
                "date": day(&r.date),
                "summary": r.summary,
                "partner": r.partner,
                "debits": legs(&r.lines, Side::Debit),
                "credits": legs(&r.lines, Side::Credit),
            })
        })
        .collect();
    let accounts: Vec<_> = p
        .ledger
        .iter()
        .map(|(name, rows)| {
            let all: Vec<_> = rows
                .iter()
                .map(|r| {
                    let more = if r.others.len() > 1 { "ほか" } else { "" };
                    let other = format!("{}{more}", r.others.first().map_or("", |s| s));
                    json!([no(r.no), day(&r.date), r.summary, other, amount(r.debit), amount(r.credit), yen(r.balance)])
                })
                .collect();
            json!({
                "name": name,
                "rows": all,
                "debit": yen(rows.iter().map(|r| r.debit).sum()),
                "credit": yen(rows.iter().map(|r| r.credit).sum()),
                "balance": yen(rows.last().map_or(0, |r| r.balance)),
            })
        })
        .collect();
    json!({
        "journal": journal,
        "debit": yen(sum(Side::Debit)),
        "credit": yen(sum(Side::Credit)),
        "accounts": accounts,
    })
}

/// 珍しい漢字や絵文字など、上の書体にない文字に使う
const SPARES: [&str; 3] = ["YuGothR.ttc", "seguisym.ttf", "seguiemj.ttf"];

/// 標準と太字の書体と、あれば予備の書体を読む
fn fonts() -> Result<Vec<Font>> {
    let windows = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    let folders = [windows.join("Fonts"), PathBuf::from("/usr/share/fonts/opentype/noto")];
    let read = |path: PathBuf| std::fs::read(path).ok().and_then(|data| Font::new(Bytes::new(data), 0));
    let pairs = FONTS.iter().flat_map(|pair| folders.iter().map(move |f| (f.join(pair.0), f.join(pair.1))));
    let mut fonts = pairs
        .into_iter()
        .find_map(|(plain, bold)| Some(vec![read(plain)?, read(bold)?]))
        .ok_or_else(|| Error::Print("日本語の書体が見つかりません".into()))?;
    fonts.extend(SPARES.iter().filter_map(|name| read(folders[0].join(name))));
    Ok(fonts)
}

/// Typstに渡すもの。ファイルやネットワークは見せない
struct Desk {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
}

impl World for Desk {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    fn main(&self) -> FileId {
        self.main.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() { Ok(self.main.clone()) } else { Err(FileError::AccessDenied) }
    }
    fn file(&self, _: FileId) -> FileResult<Bytes> {
        Err(FileError::AccessDenied)
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }
    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

fn failed(e: &SourceDiagnostic) -> Error {
    Error::Print(e.message.to_string())
}

/// 紙面に並べる。摘要などの文字は、命令として読まれないように、データとして渡す
fn arrange(layout: &str, data: &Value) -> Result<PagedDocument> {
    let fonts = fonts()?;
    let mut inputs = Dict::new();
    inputs.insert("data".into(), data.to_string().into_value());
    inputs.insert("font".into(), fonts[0].info().family.as_str().into_value());
    let desk = Desk {
        library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
        book: LazyHash::new(FontBook::from_fonts(&fonts)),
        fonts,
        main: Source::detached(layout),
    };
    let document = typst::compile(&desk).output.map_err(|e| failed(&e[0]));
    // 使い終わった計算の控えを、メモリーに残さない
    typst::comemo::evict(0);
    document
}
