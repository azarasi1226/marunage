use super::EntryInput;
use crate::{EntryRepository, Result};
use domain::Revision;

pub fn register(entries: &mut dyn EntryRepository, year: u16, input: &EntryInput) -> Result<i64> {
    entries.append(Revision::create(input.read(year)?))
}
