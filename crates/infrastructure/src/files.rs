//! このPCにある、明細と領収書のファイル。
use application::{Error, Paper, PaperKind, Result, SourceContent, SourceFile, SourceFiles};
use image::{DynamicImage, ImageDecoder, ImageReader, codecs::jpeg::JpegEncoder};
use sha2::{Digest, Sha256};
use std::{io::Cursor, path::Path};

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
                return Err(Error::File("Excelは、CSVで保存し直してください".into()));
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
    reader.records().map(row).collect::<csv::Result<_>>().map_err(|_| Error::NotStatement)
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
        assert!(decode(b"PK\x03\x04\x00\x00").is_err());
    }

    #[test]
    fn shows_only_receipts_that_exist() {
        let why = |path: &str| LocalFiles.show(path.as_ref()).unwrap_err().to_string();
        assert!(why("calc.exe").ends_with("写真かPDFではありません"));
        assert!(why("ない.JPG").ends_with("元の場所にありません"));
    }
}
