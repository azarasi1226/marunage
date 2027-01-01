//! 下書き。AIが案を作り、人が承認すると仕訳になる。
mod aggregate;
mod body;
mod new_draft;
mod purse;
mod repository;

pub use aggregate::{Draft, TWIN_DAYS, approve_all, check_year};
pub use body::{DraftBody, DraftLine, Spot};
pub use new_draft::{NewDraft, NewDraftSet};
pub use purse::Purse;
pub use repository::DraftRepository;
