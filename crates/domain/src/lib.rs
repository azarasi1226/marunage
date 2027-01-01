//! 帳簿の決まり。画面もデータベースも知らない。
//!
//! 値(番号、日付、金額、科目の名前、摘要、割合)は、正しいものしか作れない。
//! まとまりごとにフォルダを分け、本体は `aggregate.rs`、保存先への約束は `repository.rs` に書く。
//! 決まりを持つ値は、テストと一緒に1つのファイルに書く。`mod.rs` は目次だけにする。

mod account;
mod amount;
mod chat;
mod closing;
mod date;
mod draft;
mod entry;
mod error;
mod ids;
mod mistake;
mod month;
mod opening;
mod ratio;
mod reason;
mod recurring;
mod source;
mod stock;
pub mod text;
mod title;
mod year;

pub use account::{
    Account, AccountId, AccountName, AccountRepository, Chart, Kind, NewAccount, Part, Place, Standard, Statement,
    find_account, find_named, find_standard, guess_place, places_for, standard_id,
};
pub use amount::Amount;
pub use chat::{Chat, ChatRepository, Message};
pub use closing::{ClosingRepository, Closings, carry_over, check_open, is_closed};
pub use date::Date;
pub use draft::{
    Draft, DraftBody, DraftLine, DraftRepository, NewDraft, NewDraftSet, Purse, Spot, TWIN_DAYS, approve_all,
    check_year,
};
pub use entry::{
    Action, Entry, EntryBody, EntryNo, EntryRepository, Line, Partner, Recorded, Rev, Revision, Side, Summary,
};
pub use error::{Error, Result};
pub use mistake::{Booked, Distinct, DistinctRepository, Double, Typo, find_doubles, find_typos};
pub use month::Month;
pub use opening::{OpeningBalance, OpeningRepository, StartYear};
pub use ratio::{BusinessRatio, Ratio, RatioRepository};
pub use reason::Reason;
pub use recurring::{Happened, MonthState, Recurring, RecurringKey, Watch, WatchRepository, find_recurring};
pub use source::{
    Layout, MoneyColumns, PaperRow, PaperStatement, Receipt, Sorting, Source, SourceGroup, SourceItem, SourceKind,
    SourceRepository, source_key,
};
pub use stock::{Stock, StockRepository};
pub use title::Title;
pub use year::{AutoEntry, AutoKind, AutoLine, Balances, Year};
