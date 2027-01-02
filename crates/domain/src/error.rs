use crate::EntryNo;
use std::fmt;

/// できなかった理由。画面に出す文は `Display` に書く
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// 日付として読めない
    BadDate,
    /// 開いている年の外の日付。中身は開いている年
    DateOutside(u16),
    /// 切り替えられない年の日付。中身は、切り替えられる一番古い年と新しい年
    DateOutOfReach(u16, u16),
    /// 金額が1円以上の整数でない
    BadAmount,
    /// 摘要が空
    EmptySummary,
    /// 借方か貸方の行がない
    MissingSide,
    /// 借方と貸方に同じ科目がある
    SameSides,
    /// 借方と貸方の合計が合わない
    Unbalanced { debit: i64, credit: i64 },
    /// 見ていた版のあとに、ほかで変更された
    Conflict,
    /// 仕訳が見つからない
    NotFound,
    /// 勘定科目が見つからない
    UnknownAccount,
    /// 科目を選んでいない
    NoAccount,
    /// 題名が空
    EmptyTitle,
    /// 提案の理由が空
    EmptyReason,
    /// 何も選ばれていない、または案が1件もない
    Empty,
    /// 同じ仕訳への案が2件以上ある
    SameEntry(EntryNo),
    /// 同じお金の動きが、もう帳簿に登録済みかもしれない
    Twin(EntryNo),
    /// 同じ領収書が2枚以上あるかもしれない。中身は枚数
    SameReceipt(usize),
    /// AIの案で、何で払ったか、何で受け取ったかが空いている
    NoPayment,
    /// 個人のお金どうしの動き。帳簿には入れない
    Private,
    /// 費用でない科目を按分しようとした
    NotExpense,
    /// 割合が0から100までの数字でない
    BadPercent,
    /// 在庫が0円以上の整数でない
    BadStock,
    /// 開始残高に入れられない科目
    NotOpening,
    /// 仕訳のある年より後から使い始めようとした。中身は一番古い仕訳の年
    StartTooLate(u16),
    /// 開始残高に、同じ科目が2つある。中身は科目の名前
    SameAccount(String),
    /// 締めた年を変えようとした
    Closed(u16),
    /// 科目の名前が空
    EmptyName,
    /// 欄の名前と、入れられる文字の数
    TooLong(&'static str, usize),
    /// 科目の名前に、使えない文字がある
    BadName,
    /// 同じ名前の科目がもうある
    TakenName,
    /// 計算で使う科目や、足せない分類を変えようとした
    FixedAccount,
    /// はじめからある科目の名前を変えようとした
    StandardName,
    /// その分類の科目を載せられない場所
    BadPlace,
    /// 使っている仕訳や下書きがあるので、科目を消せない
    AccountInUse,
    /// 先に締める年が残っている
    CloseFirst(u16),
    /// まだ終わっていない年を締めようとした
    YearNotOver(u16),
    /// 締めていない年の締めを外そうとした
    NotClosed(u16),
    /// 何も入っていない年を締めようとした
    NothingToClose(u16),
    /// 削除の案を直そうとした
    DeleteDraft,
    /// このソフトのバックアップではないか、壊れている
    BadBackup,
    /// 何も書かずに、AIに頼もうとした
    NothingAsked,
    /// 日付と金額のそろった行が、1つもなかった
    NotStatement,
    /// 使い始めより前の行しかなかった
    OldRows,
    /// ほかの年の行しかない
    OtherYear(u16),
    /// 年の決まったチャットから、ほかの年を変えようとした
    OnlyYear(u16),
    /// 同じファイルを、ほかの年でまだ仕分けていない
    WaitingIn(u16),
    /// 締める年に、承認待ちが残っている
    DraftsLeft(u16, usize),
    /// 写真に領収書がなかった
    NoReceipt,
    /// 読めない形式の写真
    BadPhoto,
    /// 取り込み済みのファイル
    SameFile,
    /// どの口座の明細か決まっていない
    NoWallet,
    /// 口座に選べない科目
    NotWallet,
    /// ファイルを開けなかった理由
    File(String),
    /// PDFを作れなかった理由
    Print(String),
    /// 終わる前に、本人が止めた
    Stopped,
    /// AIが動かなかった理由
    Ai(String),
    /// 帳簿のファイルを読み書きできなかった理由
    Storage(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadDate => write!(f, "日付を確かめてください(例: 6/13)"),
            Self::DateOutside(year) => write!(f, "{year}年の日付を入れてください"),
            Self::DateOutOfReach(from, to) => write!(f, "{from}年から{to}年までの日付を入れてください"),
            Self::BadAmount => write!(f, "金額は1円以上の整数で入れてください"),
            Self::EmptySummary => write!(f, "摘要を入れてください"),
            Self::MissingSide => write!(f, "借方と貸方の両方が必要です"),
            Self::SameSides => write!(f, "借方と貸方に同じ科目があります"),
            Self::Unbalanced { debit, credit } => {
                write!(f, "借方{debit}円と貸方{credit}円が合いません")
            }
            Self::Conflict => write!(f, "内容が変わっています。読み直してください"),
            Self::NotFound => write!(f, "仕訳が見つかりません"),
            Self::UnknownAccount => write!(f, "勘定科目が見つかりません"),
            Self::NoAccount => write!(f, "科目を選んでください"),
            Self::EmptyTitle => write!(f, "承認待ちセッションの名前を入れてください"),
            Self::EmptyReason => write!(f, "提案の理由を入れてください"),
            Self::Empty => write!(f, "下書きが1件もありません"),
            Self::SameEntry(no) => write!(f, "No.{no} への案が2件以上あります。1件にまとめてください"),
            Self::Private => write!(f, "個人のお金どうしの動きなので、帳簿には入れません"),
            Self::Twin(no) => write!(f, "No.{no} で登録済みかもしれません。違うものなら「別の支払い」を選んでください"),
            Self::SameReceipt(n) => write!(f, "同じ領収書と思われるものが{n}枚あります。何枚入れるかを選んでください"),
            Self::NoPayment => {
                write!(f, "何で払ったか(何で受け取ったか)が空いています。推測で埋めず、ユーザーに聞いてください")
            }
            Self::NotExpense => write!(f, "家事按分は、費用の科目だけに使えます"),
            Self::BadPercent => write!(f, "割合は0から100までの数字で入れてください"),
            Self::BadStock => write!(f, "在庫は0円以上の整数で入れてください"),
            Self::NotOpening => write!(f, "開始残高に入れるのは、資産と負債の科目だけです"),
            Self::StartTooLate(year) => write!(f, "{year}年の仕訳があるので、それより後からは始められません"),
            Self::SameAccount(name) => write!(f, "「{name}」が2つあります"),
            Self::EmptyName => write!(f, "名前を入れてください"),
            Self::TooLong(what, max) => write!(f, "{what}は{max}文字までです。短くしてください"),
            Self::BadName => write!(f, "名前に空白と / + は使えません"),
            Self::TakenName => write!(f, "同じ名前の科目があります"),
            Self::FixedAccount => write!(f, "この科目は計算に使うので変えられません"),
            Self::StandardName => write!(f, "はじめからある科目の名前は変えられません"),
            Self::BadPlace => write!(f, "この科目は、そこには載せられません"),
            Self::AccountInUse => {
                write!(f, "使っている仕訳があるので消せません。「仕訳の候補に出さない」にチェックを入れてください")
            }
            Self::Closed(year) => write!(f, "{year}年は締めています。直すには、先に締めを外してください"),
            Self::CloseFirst(year) => write!(f, "先に{year}年を締めてください"),
            Self::YearNotOver(year) => write!(f, "{year}年が終わってから締めてください"),
            Self::NotClosed(year) => write!(f, "{year}年は締めていません"),
            Self::NothingToClose(year) => write!(f, "{year}年には、まだ何も入っていません"),
            Self::DeleteDraft => write!(f, "削除の案は直せません"),
            Self::BadBackup => write!(f, "このソフトのバックアップではないか、壊れています"),
            Self::NothingAsked => write!(f, "頼みたいことを入れてください"),
            Self::NotStatement => write!(f, "明細として読めませんでした"),
            Self::OtherYear(year) => write!(f, "{year}年の分です。{year}年に切り替えて取り込んでください"),
            Self::OnlyYear(year) => {
                write!(
                    f,
                    "このチャットで作れるのは、{year}年の分だけです。ほかの年は、画面でその年に切り替えてから頼んでください"
                )
            }
            Self::WaitingIn(year) => {
                write!(f, "{year}年で、まだ仕分けていません。先に仕分けるか、一覧から外してください")
            }
            Self::DraftsLeft(year, n) => {
                write!(f, "{year}年の承認待ちが{n}件残っています。先に承認か却下をしてください")
            }
            Self::OldRows => write!(f, "使い始める前の行しかありません"),
            Self::NoReceipt => write!(f, "領収書も明細も見つかりませんでした"),
            Self::BadPhoto => write!(f, "この写真は開けません。JPGかPNGにして入れてください"),
            Self::SameFile => write!(f, "取り込み済みのファイルです"),
            Self::NoWallet => write!(f, "口座・カードか、支払い方法を選んでください"),
            Self::NotWallet => write!(f, "口座に選べるのは、資産と負債の科目だけです"),
            Self::File(e) => write!(f, "ファイルを開けませんでした: {e}"),
            Self::Print(e) => write!(f, "PDFを作れませんでした: {e}"),
            Self::Stopped => write!(f, "途中でやめました"),
            Self::Ai(e) => write!(f, "{e}"),
            Self::Storage(e) => write!(f, "帳簿のファイルでエラーが起きました: {e}"),
        }
    }
}
impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
