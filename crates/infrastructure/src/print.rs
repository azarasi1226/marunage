//! 帳簿と決算書のPDF。紙面は `print/` のTypstのファイルに書き、ここでは文字にした中身を渡す。
use application::{Error, Item, LineView, Printer, Printout, Result, Section, Side, format_yen};
use serde_json::{Value, json};
use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};
use typst::{
    Library, LibraryExt, World,
    diag::{FileError, FileResult},
    foundations::{Bytes, Datetime, Dict, Duration, IntoValue},
    syntax::{FileId, Source},
    text::{Font, FontBook},
    utils::LazyHash,
};

use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

/// 紙面で共通に使う見た目
const STYLE: &str = include_str!("print/style.typ");
const STATEMENTS: &str = include_str!("print/statements.typ");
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
    fn print(&self, printout: &Printout, folder: &Path) -> Result<Vec<PathBuf>> {
        let fonts = fonts()?;
        let head = json!({
            "year": printout.year,
            "made": printout.made.to_string().replace('-', "/"),
            "closed": printout.closed,
        });
        let papers = [("決算書", STATEMENTS, statements(printout)), ("帳簿", LEDGER, ledger(printout))];
        let made = papers.into_iter().map(|(name, layout, body)| {
            Ok((name, render(&fonts, &format!("{STYLE}\n{layout}"), &json!({"head": head, "body": body}))?))
        });
        // 両方作れてから保存する
        let made = made.collect::<Result<Vec<_>>>()?;
        let failed = |e: std::io::Error| Error::Print(e.to_string());
        let path = |n: usize, name: &str| {
            let more = if n > 1 { format!(" ({n})") } else { String::new() };
            folder.join(format!("{}年 {name}{more}.pdf", printout.year))
        };
        let free = (1..).find(|n| made.iter().all(|(name, _)| !path(*n, name).exists())).unwrap_or(1);
        let save = |(name, pdf): (&str, Vec<u8>)| {
            let path = path(free, name);
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(failed)?
                .write_all(&pdf)
                .map_err(failed)?;
            Ok(path)
        };
        made.into_iter().map(save).collect()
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

fn statements(p: &Printout) -> Value {
    let s = &p.profit;
    let mut parts = vec![part("売上", &s.sales)];
    if s.uses_stock {
        parts.push(part("売上原価", &s.goods));
    }
    parts.push(part("経費", &s.costs));
    for (name, section) in [("専従者給与", &s.family), ("貸倒引当金", &s.reserve)] {
        if !section.items.is_empty() {
            parts.push(part(name, section));
        }
    }
    let b = &p.balance_sheet;
    let mut capital = part("資本の部", &b.capital);
    capital["amount"] = yen(b.capital.amount + p.gain).into();
    json!({
        "profit": parts,
        "gain": yen(p.gain),
        "assets": part("資産の部", &b.assets),
        "debts": part("負債の部", &b.debts),
        "capital": capital,
        // 右側の合計。左側と同じになる
        "opening": yen(b.debts.opening + b.capital.opening),
        "amount": yen(b.debts.amount + b.capital.amount + p.gain),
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

/// 摘要などの文字は、命令として読まれないように、データとして渡す
fn render(fonts: &[Font], layout: &str, data: &Value) -> Result<Vec<u8>> {
    let mut inputs = Dict::new();
    inputs.insert("data".into(), data.to_string().into_value());
    inputs.insert("font".into(), fonts[0].info().family.as_str().into_value());
    let desk = Desk {
        library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
        book: LazyHash::new(FontBook::from_fonts(fonts)),
        fonts: fonts.to_vec(),
        main: Source::detached(layout),
    };
    let failed = |e: &typst::diag::SourceDiagnostic| Error::Print(e.message.to_string());
    let document = typst::compile::<PagedDocument>(&desk).output.map_err(|e| failed(&e[0]))?;
    // 読み上げ用の印は、仕訳が多いとファイルを何倍にもするので付けない
    let options = PdfOptions { tagged: false, ..Default::default() };
    let pdf = typst_pdf::pdf(&document, &options).map_err(|e| failed(&e[0]));
    // 使い終わった計算の控えを、メモリーに残さない
    typst::comemo::evict(0);
    pdf
}
