use super::Opening;
use crate::{AccountRepository, OpeningRepository, Result, Standard};
use domain::standard_id;

pub fn saved_opening(store: &(impl OpeningRepository + AccountRepository + ?Sized)) -> Result<Opening> {
    let Some(e) = store.opening()? else { return Ok(Opening::default()) };
    if e.deleted {
        return Ok(Opening { rev: Some(e.rev), ..Default::default() });
    }
    let capital = standard_id(&store.accounts()?, Standard::Capital)?;
    let items = e.body.lines().iter().filter(|l| l.account_id() != capital);
    let items = items.map(|l| (Some(l.account_id()), l.amount().yen().to_string()));
    Ok(Opening { rev: Some(e.rev), year: e.body.date().year(), items: items.collect() })
}
