//! ソフトの機能。画面は [`Ledger`]、AIは [`Assistant`] を呼ぶだけにする。
//!
//! 打ったままの文字を受け取り、domainの値にして、決まりを確かめてもらい、保存する。
//! 決まりそのものはdomainに書く。
//!
//! まとまりごとにフォルダを分け、1つの機能を1つのファイルに書く。
//! ファイル名は機能の名前と同じにし、いくつかの機能で使うものは `mod.rs` に置く。
//!
//! 機能は、使うリポジトリやQueryServiceだけを引数で受け取る関数にする。
//! 2つ以上使うときは `impl A + B + ?Sized` で並べる。並べていないものには触れない。

mod account;
mod ai;
mod assistant;
mod backup;
mod chat;
mod closing;
mod draft;
mod entry;
mod ledger;
mod mistake;
mod opening;
mod ratio;
mod recurring;
mod report;
mod source;
mod stock;
mod sync;
mod text;
mod theme;

pub use account::AccountInput;
pub use ai::{ChosenAi, ChosenAiRepository};
pub use assistant::{AI_GUIDE, Assistant};
pub use backup::{Backup, BackupStore, Glance};
pub use chat::{
    Ai, AiState, ChatQueryService, ChatSummary, ChatView, ChatsQueryService, DraftedView, Heard, Paper, PaperKind,
    Prompt,
};
pub use closing::Change;
pub use domain::{
    Account, AccountId, AccountRepository, Action, AutoKind, Booked, Chat, ChatRepository, ClosingRepository, Date,
    DistinctRepository, Double, Draft, DraftBody, DraftLine, DraftRepository, EntryNo, EntryRepository, Error, Kind,
    Message, Month, MonthState, OpeningBalance, OpeningRepository, Part, Place, Purse, Ratio, RatioRepository,
    Recorded, Recurring, RecurringKey, Result, Rev, Side, Source, SourceKind, SourceRepository, Spot, Standard,
    Statement, StockRepository, Typo, WatchRepository, find_named, find_standard, guess_place, is_closed, places_for,
};
pub use draft::{DraftInput, DraftSet, DraftView, PendingQueryService, Proposal};
pub use entry::{
    EntriesQueryService, EntryInput, EntryView, Filter, Found, HistoryQueryService, LineInput, LineView, month_of,
};
pub use ledger::Ledger;
pub use mistake::{BookedQueryService, DoubleView, Mistakes};
pub use opening::{FirstYearQueryService, Opening};
pub use recurring::{HappenedQueryService, HiddenView, MonthView, RecurringView, Recurrings};
pub use report::{
    AutoEntryView, Balance, BalanceForm, BalanceSheet, Books, FormPart, FormRow, Item, JournalRow, LedgerAccount,
    Pages, Picture, Posting, Printer, Printout, Profit, ProfitForm, Section, Sheet, TotalsQueryService,
};
pub use source::{
    OtherRows, PastItem, PastItemsQueryService, ReadJob, SortJob, Sorted, SourceContent, SourceFile, SourceFiles,
    SourceView, SourcesQueryService,
};
pub use sync::OutsideChangesQueryService;
pub use text::{format_yen, read_yen};
pub use theme::{Accent, Theme, ThemeRepository};

/// 保存先に求めることの全部。窓口([`Ledger`]と[`Assistant`])だけが持ち、ユースケースには渡さない。
/// SQLiteの実装は `infrastructure` にある。
/// 集約を保存し、直すために取り出すのが `〜Repository`、画面に出すために読むのが `〜QueryService`
pub trait Store:
    EntryRepository
    + DraftRepository
    + AccountRepository
    + OpeningRepository
    + RatioRepository
    + ClosingRepository
    + StockRepository
    + WatchRepository
    + DistinctRepository
    + ChatRepository
    + SourceRepository
    + ThemeRepository
    + ChosenAiRepository
    + BackupStore
    + EntriesQueryService
    + HistoryQueryService
    + PendingQueryService
    + TotalsQueryService
    + FirstYearQueryService
    + HappenedQueryService
    + BookedQueryService
    + OutsideChangesQueryService
    + ChatsQueryService
    + ChatQueryService
    + SourcesQueryService
    + PastItemsQueryService
{
}
impl<T> Store for T where
    T: EntryRepository
        + DraftRepository
        + AccountRepository
        + OpeningRepository
        + RatioRepository
        + ClosingRepository
        + StockRepository
        + WatchRepository
        + DistinctRepository
        + ChatRepository
        + SourceRepository
        + ThemeRepository
        + ChosenAiRepository
        + BackupStore
        + EntriesQueryService
        + HistoryQueryService
        + PendingQueryService
        + TotalsQueryService
        + FirstYearQueryService
        + HappenedQueryService
        + BookedQueryService
        + OutsideChangesQueryService
        + ChatsQueryService
        + ChatQueryService
        + SourcesQueryService
        + PastItemsQueryService
{
}
