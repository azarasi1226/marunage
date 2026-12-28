//! 年の締め。
use crate::{Ledger, Result};
use domain::Closings;

mod close;
mod closed_through;
mod closing_changes;
mod next_to_close;
mod reopen;
pub use closing_changes::Change;

impl Ledger {
    fn closings(&self) -> Result<Closings> {
        Ok(Closings { start: self.start_year()?, through: self.store.closed_through()? })
    }
}
