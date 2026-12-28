use domain::DomainError;
use std::fmt;

#[derive(Debug)]
pub enum Error {
    Invalid(DomainError),
    /// 見ていた版のあとに、ほかで変更された
    Conflict,
    NotFound,
    UnknownAccount,
    /// 科目を選んでいない
    NoAccount,
    EmptyTitle,
    EmptyReason,
    /// 何も選ばれていない、または案が1件もない
    Empty,
    /// 同じ仕訳への案を2件以上選んだ
    SameEntry(i64),
    /// 費用でない科目を按分しようとした
    NotExpense,
    BadPercent,
    /// 開始残高に入れられない科目
    NotOpening,
    SameAccount(String),
    /// 締めた年を変えようとした
    Closed(u16),
    EmptyName,
    BadName,
    TakenName,
    /// 計算で使う科目や、足せない分類を変えようとした
    FixedAccount,
    BadPlace,
    AccountInUse,
    /// 先に締める年が残っている
    CloseFirst(u16),
    NotClosed(u16),
    /// 何も入っていない年を締めようとした
    NothingToClose(u16),
    Storage(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(e) => e.fmt(f),
            Self::Conflict => write!(f, "内容が変わっています。読み直してください"),
            Self::NotFound => write!(f, "仕訳が見つかりません"),
            Self::UnknownAccount => write!(f, "勘定科目が見つかりません"),
            Self::NoAccount => write!(f, "科目を選んでください"),
            Self::EmptyTitle => write!(f, "変更案の題名を入れてください"),
            Self::EmptyReason => write!(f, "提案の理由を入れてください"),
            Self::Empty => write!(f, "下書きが1件もありません"),
            Self::SameEntry(no) => write!(f, "No.{no} への案が2件以上あります。1件だけ選んでください"),
            Self::NotExpense => write!(f, "家事按分は、費用の科目だけに使えます"),
            Self::BadPercent => write!(f, "割合は0から100までの数字で入れてください"),
            Self::NotOpening => write!(f, "開始残高に入れるのは、資産と負債の科目だけです"),
            Self::SameAccount(name) => write!(f, "「{name}」が2つあります"),
            Self::EmptyName => write!(f, "名前を入れてください"),
            Self::BadName => write!(f, "名前に空白と / + は使えません"),
            Self::TakenName => write!(f, "同じ名前の科目があります"),
            Self::FixedAccount => write!(f, "この科目は計算に使うので変えられません"),
            Self::BadPlace => write!(f, "この科目は、そこには載せられません"),
            Self::AccountInUse => write!(f, "使っている仕訳があるので消せません。「選ぶときに出す」を外してください"),
            Self::Closed(year) => write!(f, "{year}年は締めています。直すには、先に締めを外してください"),
            Self::CloseFirst(year) => write!(f, "先に{year}年を締めてください"),
            Self::NotClosed(year) => write!(f, "{year}年は締めていません"),
            Self::NothingToClose(year) => write!(f, "{year}年には、まだ何も入っていません"),
            Self::Storage(e) => write!(f, "保存でエラーが起きました: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<DomainError> for Error {
    fn from(e: DomainError) -> Self {
        Self::Invalid(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
