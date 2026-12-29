use crate::{EntryNo, EntryRepository, Error, Result};

/// 消した仕訳を、消す前の内容で戻す
pub fn restore(entries: &mut dyn EntryRepository, no: EntryNo) -> Result<()> {
    let entry = entries.find_entry(no)?.ok_or(Error::NotFound)?;
    entries.append(entry.restore()?).map(|_| ())
}
