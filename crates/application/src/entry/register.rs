use super::EntryInput;
use crate::{EntryNo, EntryRepository, Result};
use domain::Revision;

pub fn register(entries: &mut dyn EntryRepository, year: u16, input: &EntryInput) -> Result<EntryNo> {
    entries.append(Revision::create(input.read(year)?)).map(|r| r.no)
}
