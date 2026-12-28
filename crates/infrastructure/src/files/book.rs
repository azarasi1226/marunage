//! Excelなど、表計算のファイル。
use application::{Error, Result};
use calamine::{Data, ExcelDateTime, Reader, SheetType, SheetVisible, Xls, XlsError, Xlsx, XlsxError};
use std::io::Cursor;

/// 見えているシートを、上から順につなげる。何も書いていない行は、表の切れ目として空の行にする
pub fn rows(bytes: Vec<u8>) -> Result<Vec<Vec<String>>> {
    let data = Cursor::new(bytes);
    // どの形式としても開けないと理由が残らないので、パスワードだけは先に確かめる
    if matches!(Xlsx::new(data.clone()), Err(XlsxError::Password))
        || matches!(Xls::new(data.clone()), Err(XlsError::Password))
    {
        return Err(Error::File("パスワードを外して保存し直してください".into()));
    }
    let failed = |_| Error::File("Excelのファイルとして読めません".into());
    let mut book = calamine::open_workbook_auto_from_rs(data).map_err(failed)?;
    let shown = |s: &&calamine::Sheet| s.visible == SheetVisible::Visible && s.typ == SheetType::WorkSheet;
    let names: Vec<_> = book.sheets_metadata().iter().filter(shown).map(|s| s.name.clone()).collect();
    let mut rows = vec![];
    for name in &names {
        let sheet = book.worksheet_range(name).map_err(failed)?;
        if sheet.is_empty() {
            continue;
        }
        if names.len() > 1 {
            rows.extend([vec![], vec![format!("シート: {name}")]]);
        }
        rows.extend(sheet.rows().map(|row| {
            let row: Vec<_> = row.iter().map(text).collect();
            if row.iter().all(String::is_empty) { vec![] } else { row }
        }));
    }
    if rows.is_empty() { Err(Error::NotStatement) } else { Ok(rows) }
}

fn text(cell: &Data) -> String {
    match cell {
        // 計算した金額には、ごく小さな誤差が付くことがある
        Data::Float(n) if (n - n.round()).abs() < 1e-6 => format!("{:.0}", n.round() + 0.0),
        Data::DateTime(at) => date(at),
        Data::Error(_) | Data::Empty => String::new(),
        other => other.to_string().trim().into(),
    }
}

/// `2027/1/5` か `2027/1/5 10:23`。時刻だけなら `10:23`
fn date(at: &ExcelDateTime) -> String {
    let (y, m, d, hour, minute, ..) = at.to_ymd_hms_milli();
    match (at.is_duration() || at.as_f64() < 1.0, hour, minute) {
        (true, ..) => format!("{hour}:{minute:02}"),
        (_, 0, 0) => format!("{y}/{m}/{d}"),
        _ => format!("{y}/{m}/{d} {hour}:{minute:02}"),
    }
}
