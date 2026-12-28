//! ソフトの機能。画面やMCPは [`Ledger`] を呼ぶだけにする。
//!
//! 入力は打ったままの文字で受け取り、読み取りも検査もここで行う。
//! 画面ごとに同じ決まりを書かずに済ませるため。
use domain::{Amount, Date, DomainError, EntryBody, Line};
use std::fmt;

mod accounts;
mod books;
mod draft;
mod search;
mod statement;
pub use accounts::{AccountInput, AccountRepository, NewAccount, Place, Statement};
pub use books::{AutoEntry, AutoKind, Balance, Books, BooksRepository, Change, Opening, Posting, Ratio};
pub use domain::{Balances, DraftBody, DraftLine, Kind, Role, Side};
pub use draft::{Assistant, DraftInput, DraftRepository, DraftSet, DraftView, NewDraft, Proposal};
pub use search::Filter;
pub use statement::{BalanceSheet, Item, Profit, Section};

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: i64,
    pub name: String,
    /// 読みがな。自分で足した科目では空のことがある
    pub reading: String,
    pub kind: Kind,
    /// 決算書のどこに載るか。[`Place`] の番号
    pub place: i64,
    /// 自分で足した科目か
    pub own: bool,
    /// 計算で使う特別な科目の印
    pub role: Option<Role>,
    /// 選ぶときに出すか
    pub shown: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineInput {
    pub side: Side,
    /// まだ選んでいなければ0
    pub account_id: i64,
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInput {
    pub date: String,
    pub summary: String,
    pub partner: String,
    pub lines: Vec<LineInput>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineView {
    pub side: Side,
    pub account_id: i64,
    pub account_name: String,
    pub amount: i64,
}

/// 仕訳の1つの版
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryView {
    pub no: i64,
    pub rev: i64,
    pub action: Action,
    pub date: String,
    pub summary: String,
    pub partner: String,
    pub recorded_at: String,
    pub lines: Vec<LineView>,
}

impl EntryView {
    /// 「水道光熱費 / 普通預金」の形
    pub fn accounts_label(&self) -> String {
        let names = |side| {
            let v: Vec<_> = self.lines.iter().filter(|l| l.side == side).map(|l| l.account_name.as_str()).collect();
            v.join("、")
        };
        if self.lines.is_empty() {
            return String::new();
        }
        format!("{} / {}", names(Side::Debit), names(Side::Credit))
    }
    pub fn total(&self) -> i64 {
        self.lines.iter().filter(|l| l.side == Side::Debit).map(|l| l.amount).sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Create,
    Update,
    Delete,
    Restore,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Create => "作成",
            Self::Update => "変更",
            Self::Delete => "削除",
            Self::Restore => "復元",
        }
    }
}

/// 帳簿に足す1つの版
pub struct NewRevision {
    /// 使い始めの残高か。ふつうの仕訳とは互いに直せない
    pub opening: bool,
    /// 直す仕訳の番号と、見ていた版。新しい仕訳なら `None`
    pub target: Option<(i64, i64)>,
    pub action: Action,
    /// 削除のときだけ `None`
    pub body: Option<EntryBody>,
    pub reason: Option<String>,
}

/// 保存先に求めること。SQLiteの実装は `infrastructure` にある
pub trait LedgerRepository {
    /// 選ぶときに出さない科目も含めて、並び順に返す
    fn accounts(&self) -> Result<Vec<Account>>;
    /// 見ていた版が最新でなければ [`Error::Conflict`]
    fn append(&mut self, revision: NewRevision) -> Result<i64>;
    /// 使い始めの残高は含めない。科目の名前は、今の名前で返す
    fn current(&self, year: u16) -> Result<Vec<EntryView>>;
    /// 使い始めの残高の最新の版。消してあれば、消した版を返す
    fn opening(&self) -> Result<Option<EntryView>>;
    /// 古い版から順に返す
    fn history(&self, no: i64) -> Result<Vec<EntryView>>;
}

/// 保存先に求めることの全部
pub trait Repository: LedgerRepository + DraftRepository + BooksRepository + AccountRepository {}
impl<T: LedgerRepository + DraftRepository + BooksRepository + AccountRepository> Repository for T {}

/// 人が使う機能の入り口。下書きの承認はここにだけある
pub struct Ledger {
    repo: Box<dyn Repository>,
}

impl Ledger {
    pub fn new(repo: Box<dyn Repository>) -> Self {
        Self { repo }
    }
    /// 選ぶときに出す科目
    pub fn accounts(&self) -> Result<Vec<Account>> {
        Ok(self.repo.accounts()?.into_iter().filter(|a| a.shown).collect())
    }
    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        self.repo.current(year)
    }
    pub fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        self.repo.history(no)
    }
    pub fn register(&mut self, year: u16, input: &EntryInput) -> Result<i64> {
        let body = Some(parse(year, input)?);
        self.repo.append(NewRevision { opening: false, target: None, action: Action::Create, body, reason: None })
    }
    pub fn revise(&mut self, no: i64, base_rev: i64, year: u16, input: &EntryInput, reason: &str) -> Result<()> {
        let body = Some(parse(year, input)?);
        self.change(no, base_rev, Action::Update, body, reason)
    }
    pub fn remove(&mut self, no: i64, base_rev: i64, reason: &str) -> Result<()> {
        self.change(no, base_rev, Action::Delete, None, reason)
    }
    /// 消した仕訳を、消す前の内容で戻す
    pub fn restore(&mut self, no: i64) -> Result<()> {
        let history = self.repo.history(no)?;
        let [.., last, deleted] = &history[..] else { return Err(Error::NotFound) };
        if deleted.action != Action::Delete {
            return Err(Error::Conflict);
        }
        let line = |l: &LineView| Ok(Line { side: l.side, account_id: l.account_id, amount: Amount::new(l.amount)? });
        let lines = last.lines.iter().map(line).collect::<std::result::Result<Vec<_>, DomainError>>()?;
        let body = EntryBody::new(last.date.parse()?, &last.summary, &last.partner, lines)?;
        self.change(no, deleted.rev, Action::Restore, Some(body), "")
    }
    fn change(&mut self, no: i64, rev: i64, action: Action, body: Option<EntryBody>, reason: &str) -> Result<()> {
        let reason = Some(reason.trim()).filter(|r| !r.is_empty()).map(str::to_owned);
        self.repo.append(NewRevision { opening: false, target: Some((no, rev)), action, body, reason }).map(|_| ())
    }
}

fn parse(year: u16, input: &EntryInput) -> Result<EntryBody> {
    if input.lines.iter().any(|l| l.account_id == 0) {
        return Err(Error::NoAccount);
    }
    let lines = input
        .lines
        .iter()
        .map(|l| Ok(Line { side: l.side, account_id: l.account_id, amount: parse_amount(&l.amount)? }))
        .collect::<std::result::Result<Vec<_>, DomainError>>()?;
    Ok(EntryBody::new(parse_date(&input.date, year)?, &input.summary, &input.partner, lines)?)
}

/// 全角の数字と記号を半角にする
fn half_width(s: &str) -> String {
    s.trim()
        .chars()
        .map(|c| match c {
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            _ => c,
        })
        .collect()
}

/// `2027-06-13`、`6/13`、`0613` を読む。年がなければ会計年度を使う
fn parse_date(s: &str, year: u16) -> std::result::Result<Date, DomainError> {
    let s = half_width(s);
    let num = |t: &str| t.parse::<u16>().map_err(|_| DomainError::BadDate);
    let small = |t: &str| t.parse::<u8>().map_err(|_| DomainError::BadDate);
    let parts: Vec<_> = s.split(['/', '-', '.']).collect();
    match parts[..] {
        [y, m, d] => Date::new(num(y)?, small(m)?, small(d)?),
        [m, d] => Date::new(year, small(m)?, small(d)?),
        [md] if md.len() == 4 && md.is_ascii() => Date::new(year, small(&md[..2])?, small(&md[2..])?),
        _ => Err(DomainError::BadDate),
    }
}

/// `5,000`、`5000円` を読む
fn parse_amount(s: &str) -> std::result::Result<Amount, DomainError> {
    let s = half_width(s).replace(['\u{ffe5}', '\\', '¥', ',', '円'], "");
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(DomainError::BadAmount);
    }
    Amount::new(s.parse().map_err(|_| DomainError::BadAmount)?)
}

/// 入力の途中の金額を読む。読めなければ `None`
pub fn read_yen(s: &str) -> Option<i64> {
    parse_amount(s).ok().map(Amount::yen)
}

/// `5,000円` の形にする
pub fn format_yen(yen: i64) -> String {
    let digits = yen.unsigned_abs().to_string();
    let mut out = String::from(if yen < 0 { "-" } else { "" });
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out + "円"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_people_type() {
        for s in ["2027-06-13", "6/13", "0613", "\u{ff16}\u{ff0f}\u{ff11}\u{ff13}", " 6.13 "] {
            assert_eq!(parse_date(s, 2027).unwrap().to_string(), "2027-06-13", "{s}");
        }
        for s in ["", "13", "2/30", "あああ", "6/13/1/1"] {
            assert!(parse_date(s, 2027).is_err(), "{s}");
        }
        for s in ["5000", "5,000円", "\u{ff15}\u{ff0c}\u{ff10}\u{ff10}\u{ff10}", "¥5000"] {
            assert_eq!(parse_amount(s).unwrap().yen(), 5000, "{s}");
        }
        for s in ["", "0", "-5", "1.5", "+5", "99999999999999999999"] {
            assert!(parse_amount(s).is_err(), "{s}");
        }
    }

    #[test]
    fn formats_yen() {
        assert_eq!(format_yen(0), "0円");
        assert_eq!(format_yen(999), "999円");
        assert_eq!(format_yen(-1234567), "-1,234,567円");
    }
}
