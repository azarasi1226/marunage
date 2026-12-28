//! ソフトの機能。画面やMCPは [`Ledger`] を呼ぶだけにする。
//!
//! 打ったままの文字を受け取り、domainの値にして、決まりを確かめてもらい、保存する。
//! 決まりそのものはdomainに書く。
//!
//! まとまりごとにフォルダを分け、1つの機能を1つのファイルに書く。
//! ファイル名は機能の名前と同じにし、いくつかの機能で使うものは `mod.rs` に置く。

mod account;
mod assistant;
mod closing;
mod draft;
mod entry;
mod opening;
mod ratio;
mod report;
mod text;

pub use account::AccountInput;
pub use assistant::Assistant;
pub use closing::Change;
pub use domain::{
    Account, AccountRepository, Action, AutoEntry, AutoKind, ClosingRepository, Draft, DraftBody, DraftLine,
    DraftRepository, DraftSet, Entry, EntryLine, EntryRepository, Error, Kind, OpeningRepository, Place, Ratio,
    RatioRepository, Result, Role, Side, Statement,
};
pub use draft::{DraftInput, Proposal};
pub use entry::{EntryInput, Filter, LineInput};
pub use opening::Opening;
pub use report::{Balance, BalanceSheet, Books, Item, Posting, Profit, ReportRepository, Section};
pub use text::{format_yen, read_yen};

/// 保存先に求めることの全部。SQLiteの実装は `infrastructure` にある
pub trait Repository:
    EntryRepository
    + DraftRepository
    + AccountRepository
    + OpeningRepository
    + RatioRepository
    + ClosingRepository
    + ReportRepository
{
}
impl<T> Repository for T where
    T: EntryRepository
        + DraftRepository
        + AccountRepository
        + OpeningRepository
        + RatioRepository
        + ClosingRepository
        + ReportRepository
{
}

/// 人が使う機能の入り口。下書きの承認はここにだけある
pub struct Ledger {
    repo: Box<dyn Repository>,
}

impl Ledger {
    pub fn new(repo: Box<dyn Repository>) -> Self {
        Self { repo }
    }
}
