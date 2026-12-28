//! 年の締め。
use crate::{ClosingRepository, FirstYearQueryService, OpeningRepository, Result, opening::start_year};
use domain::Closings;

mod close;
mod closed_through;
mod closing_changes;
mod next_to_close;
mod reopen;
pub(crate) use close::close;
pub(crate) use closed_through::closed_through;
pub use closing_changes::Change;
pub(crate) use closing_changes::closing_changes;
pub(crate) use next_to_close::next_to_close;
pub(crate) use reopen::reopen;

fn closings(store: &(impl OpeningRepository + FirstYearQueryService + ClosingRepository + ?Sized)) -> Result<Closings> {
    Ok(Closings { start: start_year(store)?, through: store.closed_through()? })
}
