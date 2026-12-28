//! ソフトの機能。画面やMCPは [`Ledger`] を呼ぶだけにする。
//!
//! 入力は打ったままの文字で受け取り、読み取りも検査もここで行う。
//! 画面ごとに同じ決まりを書かずに済ませるため。
//!
//! まとまりごとにフォルダを分け、1つの機能を1つのファイルに書く。
//! ファイル名は機能の名前と同じにし、いくつかの機能で使うものは `mod.rs` に置く。

mod account;
mod assistant;
mod closing;
mod draft;
mod entry;
mod error;
mod opening;
mod ratio;
mod report;
mod text;

pub use account::{Account, AccountInput, AccountRepository, NewAccount, Place, Statement};
pub use assistant::Assistant;
pub use closing::{Change, ClosingRepository};
pub use domain::{Balances, DraftBody, DraftLine, Kind, Role, Side};
pub use draft::{DraftInput, DraftRepository, DraftSet, DraftView, NewDraft, Proposal};
pub use entry::{Action, EntryInput, EntryRepository, EntryView, Filter, LineInput, LineView, NewRevision};
pub use error::{Error, Result};
pub use opening::{Opening, OpeningRepository};
pub use ratio::{Ratio, RatioRepository};
pub use report::{AutoEntry, AutoKind, Balance, BalanceSheet, Books, Item, Posting, Profit, ReportRepository, Section};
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
