//! 帳簿の決まり。画面もデータベースも知らない。
//!
//! 値(番号、日付、金額、科目の名前、摘要、割合)は、正しいものしか作れない。
//! まとまりごとに、決まりと、保存先への約束(`〜Repository`)を置く。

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
mod recurring;
mod source;
mod stock;
pub mod text;
mod words;
mod year;

pub use account::{
    Account, AccountName, AccountRepository, Chart, Kind, NewAccount, Place, Role, Statement, find_account, role_id,
};
pub use amount::Amount;
pub use chat::{Chat, ChatRepository, Message};
pub use closing::{ClosingRepository, Closings, carry_over, check_open, is_closed};
pub use date::Date;
pub use draft::{
    Draft, DraftBody, DraftLine, DraftRepository, NewDraft, NewDraftSet, TWIN_DAYS, approve_all, check_year,
};
pub use entry::{Action, Entry, EntryBody, EntryRepository, Line, Revision, Side};
pub use error::{Error, Result};
pub use ids::{AccountId, EntryNo, Rev};
pub use mistake::{Booked, Distinct, DistinctRepository, Double, Typo, find_doubles, find_typos};
pub use month::Month;
pub use opening::{OpeningBalance, OpeningRepository};
pub use ratio::{BusinessRatio, Ratio, RatioRepository};
pub use recurring::{Happened, MonthState, Recurring, RecurringKey, Watch, WatchRepository, find_recurring};
pub use source::{
    Layout, MoneyColumns, PaperRow, PaperStatement, Receipt, Sorting, Source, SourceGroup, SourceItem, SourceKind,
    SourceRepository, source_key,
};
pub use stock::{Stock, StockRepository};
pub use words::{Partner, Reason, Summary, Title};
pub use year::{AutoEntry, AutoKind, AutoLine, Balances, Year};
