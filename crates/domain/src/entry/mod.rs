//! 仕訳。
use crate::Result;

mod body;
mod line;
mod record;
mod revision;
pub use body::EntryBody;
pub use line::{Line, Side};
pub use record::{Entry, EntryLine};
pub use revision::{Action, Revision};

pub trait EntryRepository {
    /// 見ていた版が最新でなければ [`crate::Error::Conflict`]
    fn append(&mut self, revision: Revision) -> Result<i64>;
    /// 使い始めの残高は含めない。科目の名前は、今の名前で返す
    fn current(&self, year: u16) -> Result<Vec<Entry>>;
    /// 古い版から順に返す
    fn history(&self, no: i64) -> Result<Vec<Entry>>;
}
