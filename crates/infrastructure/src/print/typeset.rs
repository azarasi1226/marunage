//! Typstを動かして、紙面に並べる。
use application::{Error, Result};
use serde_json::Value;
use std::path::PathBuf;
use typst::{
    Library, LibraryExt, World,
    diag::{FileError, FileResult, SourceDiagnostic},
    foundations::{Bytes, Datetime, Dict, Duration, IntoValue},
    syntax::{FileId, Source},
    text::{Font, FontBook},
    utils::LazyHash,
};
use typst_layout::PagedDocument;

/// 使う書体。標準と太字の組で、先にあるものを使う。最後の1組はテスト用
const FONTS: [(&str, &str); 6] = [
    ("BIZ-UDGothicR.ttc", "BIZ-UDGothicB.ttc"),
    ("YuGothR.ttc", "YuGothB.ttc"),
    ("meiryo.ttc", "meiryob.ttc"),
    ("msgothic.ttc", "msgothic.ttc"),
    ("ヒラギノ角ゴシック W3.ttc", "ヒラギノ角ゴシック W6.ttc"),
    ("NotoSansCJK-Regular.ttc", "NotoSansCJK-Bold.ttc"),
];

/// 珍しい漢字や絵文字など、上の書体にない文字に使う
const SPARES: [&str; 5] = ["YuGothR.ttc", "seguisym.ttf", "seguiemj.ttf", "Apple Symbols.ttf", "Apple Color Emoji.ttc"];

/// 標準と太字の書体と、あれば予備の書体を読む
fn fonts() -> Result<Vec<Font>> {
    let windows = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    // Windows、Mac、テストに使うLinuxの順
    let folders = [windows.join("Fonts"), "/System/Library/Fonts".into(), "/usr/share/fonts/opentype/noto".into()];
    let read = |path: PathBuf| std::fs::read(path).ok().and_then(|data| Font::new(Bytes::new(data), 0));
    let pairs = FONTS.iter().flat_map(|pair| folders.iter().map(move |f| (f.join(pair.0), f.join(pair.1))));
    let mut fonts = pairs
        .into_iter()
        .find_map(|(plain, bold)| Some(vec![read(plain)?, read(bold)?]))
        .ok_or_else(|| Error::Print("日本語の書体が見つかりません".into()))?;
    fonts.extend(SPARES.iter().filter_map(|name| folders.iter().find_map(|f| read(f.join(name)))));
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

pub fn failed(e: &SourceDiagnostic) -> Error {
    Error::Print(e.message.to_string())
}

/// 紙面に並べる。摘要などの文字は、命令として読まれないように、データとして渡す
pub fn arrange(layout: &str, data: &Value) -> Result<PagedDocument> {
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
