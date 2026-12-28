//! このPCにある明細のファイル。
use application::{Error, Result, SourceFile, SourceFiles};
use sha2::{Digest, Sha256};
use std::path::Path;

pub struct CsvFiles;

/// 1年分の明細は数百KB。間違えて選んだ大きなファイルを読まない
const LIMIT: u64 = 20 * 1024 * 1024;

impl SourceFiles for CsvFiles {
    fn open(&self, path: &Path) -> Result<SourceFile> {
        let failed = |e: std::io::Error| Error::File(e.to_string());
        if std::fs::metadata(path).map_err(failed)?.len() > LIMIT {
            return Err(Error::NotStatement);
        }
        let bytes = std::fs::read(path).map_err(failed)?;
        let digest = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into();
        Ok(SourceFile { name, digest, rows: rows(&decode(&bytes)?)? })
    }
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
}
