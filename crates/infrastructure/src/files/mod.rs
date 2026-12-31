//! このPCにある、明細と領収書のファイル。
mod book;

use application::{Error, Paper, PaperKind, Result, SourceContent, SourceFile, SourceFiles};
use domain::text::half_width;
use image::{DynamicImage, ImageDecoder, ImageReader, codecs::jpeg::JpegEncoder};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Cursor, path::Path};

pub struct LocalFiles;

/// 間違えて選んだ、大きなファイルを読まない
const LIMIT: u64 = 20 * 1024 * 1024;
/// AIに見せる画像の、長いほうの辺
const SIDE: u32 = 1568;
/// 開いて見せてよい、領収書のファイル
const PAPERS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "pdf"];

impl SourceFiles for LocalFiles {
    fn open(&self, path: &Path) -> Result<SourceFile> {
        let failed = |e: std::io::Error| Error::File(e.to_string());
        if std::fs::metadata(path).map_err(failed)?.len() > LIMIT {
            return Err(Error::File("大きすぎます(20MBまで)".into()));
        }
        let bytes = std::fs::read(path).map_err(failed)?;
        let digest = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into();
        // 拡張子は当てにならないので、中身で見分ける
        let content = match () {
            () if bytes.starts_with(b"%PDF") => SourceContent::Paper(Paper { kind: PaperKind::Pdf, data: bytes }),
            () if image::guess_format(&bytes).is_ok() => {
                SourceContent::Paper(Paper { kind: PaperKind::Jpeg, data: shrink(&bytes).ok_or(Error::BadPhoto)? })
            }
            // iPhoneの写真(HEIC)など
            () if bytes.get(4..8) == Some(b"ftyp") => return Err(Error::BadPhoto),
            () if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"\xD0\xCF\x11\xE0") => {
                SourceContent::Rows(book::rows(bytes)?)
            }
            () => SourceContent::Rows(rows(&decode(&bytes)?)?),
        };
        Ok(SourceFile { name, digest, path: path.to_string_lossy().into(), content })
    }

    fn show(&self, path: &Path) -> Result<()> {
        // 場所は帳簿に書いてあるだけなので、プログラムなどは開かない
        let kind = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        if !PAPERS.contains(&kind.as_str()) {
            return Err(Error::File("写真かPDFではありません".into()));
        }
        if !path.is_file() {
            return Err(Error::File("元の場所にありません".into()));
        }
        opener::open(path).map_err(|e| Error::File(e.to_string()))
    }
}

/// 写真の向きを直し、AIが読める大きさにする
fn shrink(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?.into_decoder().ok()?;
    let orientation = decoder.orientation().ok()?;
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    image.apply_orientation(orientation);
    if image.width().max(image.height()) > SIDE {
        image = image.resize(SIDE, SIDE, image::imageops::FilterType::Triangle);
    }
    let mut out = vec![];
    image.to_rgb8().write_with_encoder(JpegEncoder::new_with_quality(&mut out, 85)).ok()?;
    Some(out)
}

/// 日本の銀行に多いShift_JISか、UTF-8かUTF-16
fn decode(bytes: &[u8]) -> Result<String> {
    let encoding = match encoding_rs::Encoding::for_bom(bytes) {
        Some((encoding, _)) => encoding,
        None if std::str::from_utf8(bytes).is_ok() => encoding_rs::UTF_8,
        None => encoding_rs::SHIFT_JIS,
    };
    let (text, _, broken) = encoding.decode(bytes);
    // 表計算のファイルや画像を、文字として読まない
    if broken || text.contains('\0') { Err(Error::NotStatement) } else { Ok(text.into_owned()) }
}

fn rows(text: &str) -> Result<Vec<Vec<String>>> {
    let count = |c| text.chars().take(4000).filter(|x| *x == c).count();
    let delimiter = if count('\t') > count(',') { b'\t' } else { b',' };
    let mut reader =
        csv::ReaderBuilder::new().has_headers(false).flexible(true).delimiter(delimiter).from_reader(text.as_bytes());
    let row = |r: csv::Result<csv::StringRecord>| r.map(|r| r.iter().map(Into::into).collect());
    let mut rows: Vec<Vec<String>> =
        reader.records().map(row).collect::<csv::Result<_>>().map_err(|_| Error::NotStatement)?;
    if delimiter == b',' {
        mend(&mut rows);
    }
    Ok(rows)
}

/// マスに書いてあるものの種類
#[derive(PartialEq)]
enum Shape {
    Empty,
    Date,
    Number,
    Text,
}

fn shape(cell: &str) -> Shape {
    let cell = half_width(cell);
    let only = |marks: &str| cell.chars().all(|c| c.is_ascii_digit() || marks.contains(c));
    match cell.as_str() {
        "" => Shape::Empty,
        s if !s.contains(|c: char| c.is_ascii_digit()) => Shape::Text,
        _ if only("-+△▲,¥\\円") => Shape::Number,
        _ if only("/-.年月日: ") => Shape::Date,
        _ => Shape::Text,
    }
}

/// 「A, INC.」のような名前を `"` で囲まずに書くカード会社があり、その行だけ列が増える。
/// ほかの行と同じ並びになるつなぎ方が1つだけなら、元の1つのマスに戻す
fn mend(rows: &mut [Vec<String>]) {
    let mut widths = BTreeMap::<usize, usize>::new();
    rows.iter().for_each(|r| *widths.entry(r.len()).or_default() += 1);
    let Some(usual) = widths.iter().max_by_key(|(_, count)| **count).map(|(width, _)| *width) else { return };
    let shapes = |row: &[String]| row.iter().map(|c| shape(c)).collect::<Vec<_>>();
    let plain = |s: &Vec<Shape>| s.iter().all(|s| matches!(s, Shape::Text | Shape::Empty));
    let known: Vec<_> = rows.iter().filter(|r| r.len() == usual).map(|r| shapes(r)).filter(|s| !plain(s)).collect();
    let fits = |row: &[String]| {
        let row = shapes(row);
        // 備考などは、空のこともある
        let same = |(a, b)| a == b || matches!((a, b), (&Shape::Text, &Shape::Empty) | (&Shape::Empty, &Shape::Text));
        known.iter().any(|k| k.iter().zip(&row).all(same))
    };
    let join = |row: &[String]| {
        let more = row.len() - usual;
        let joined = |at: usize| [&row[..at], &[row[at..=at + more].join(",")], &row[at + more + 1..]].concat();
        let mut fit = (0..usual).map(joined).filter(|r| fits(r));
        fit.next().filter(|_| fit.next().is_none())
    };
    for width in widths.into_keys().filter(|w| *w > usual) {
        let wide = || (0..rows.len()).filter(|i| rows[*i].len() == width);
        // 1行でも戻せなければ、列の多い別の表とみなす
        let Some(mended) = wide().map(|i| Some((i, join(&rows[i])?))).collect::<Option<Vec<_>>>() else { continue };
        mended.into_iter().for_each(|(i, row)| rows[i] = row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_japanese_files() {
        let text = "日付,内容,金額\r\n2027/1/5,\"東京,電力\",\"1,234\"\r\n計\r\n";
        let (sjis, _, _) = encoding_rs::SHIFT_JIS.encode(text);
        for bytes in [&sjis[..], text.as_bytes(), format!("\u{feff}{text}").as_bytes()] {
            let rows = rows(&decode(bytes).unwrap()).unwrap();
            assert_eq!(rows, [vec!["日付", "内容", "金額"], vec!["2027/1/5", "東京,電力", "1,234"], vec!["計"]]);
        }
        assert_eq!(rows("a\tb,c\td").unwrap(), [["a", "b,c", "d"]]);
        // カンマのある名前を囲んでいない行
        let card = "山田 様,1234\n2027/2/1,本屋,980,１,１,980,\n2027/2/6,ABC, INC. (ABC.COM ),1500,１,１,1500,10.00 USD\n2027/2/7,駅,500,１,１,500,\n,,,,,2980,\n";
        let read = super::rows(card).unwrap();
        assert_eq!(read[2], ["2027/2/6", "ABC, INC. (ABC.COM )", "1500", "１", "１", "1500", "10.00 USD"]);
        assert_eq!(read[0].len(), 2);
        // 列の多い別の表は、つながない
        let two = "日,名前,円\n2027/2/1,a,100\n2027/2/2,b,200\n日,名前,場所,円\n2027/2/3,c,d,300\n";
        assert_eq!(super::rows(two).unwrap()[4], ["2027/2/3", "c", "d", "300"]);
        // 桁区切りのカンマかもしれなければ、つながない
        assert_eq!(super::rows("2027/2/1,a,100\n2027/2/2,b,200\n2027/2/3,c,1,300\n").unwrap()[2].len(), 4);
        assert!(decode(b"PK\x03\x04\x00\x00").is_err());
    }

    #[test]
    fn shows_only_receipts_that_exist() {
        let why = |path: &str| LocalFiles.show(path.as_ref()).unwrap_err().to_string();
        assert!(why("calc.exe").ends_with("写真かPDFではありません"));
        assert!(why("ない.JPG").ends_with("元の場所にありません"));
    }
}
