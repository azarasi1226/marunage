//! 取り込んだ明細と領収書。明細の1行や領収書の1枚が、下書き1件のもとになる。
mod aggregate;
mod group;
mod item;
mod kind;
mod layout;
mod paper;
mod receipt;
mod repository;
mod sorting;

pub use aggregate::Source;
pub use group::SourceGroup;
pub use item::{SourceItem, source_key};
pub use kind::SourceKind;
pub use layout::{Layout, MoneyColumns};
pub use paper::{PaperRow, PaperStatement};
pub use receipt::Receipt;
pub use repository::SourceRepository;
pub use sorting::Sorting;
