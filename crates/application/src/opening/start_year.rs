use super::opening_entry;
use crate::{OpeningRepository, Result};

pub trait FirstYearQueryService {
    /// 一番古い仕訳の年。使い始めの残高は含めない
    fn first_year(&self) -> Result<Option<u16>>;
}

/// 使い始めの年。まだ何も入っていなければ `None`
pub fn start_year(store: &(impl OpeningRepository + FirstYearQueryService + ?Sized)) -> Result<Option<u16>> {
    match opening_entry(store)? {
        Some(e) => Ok(Some(e.body.date().year())),
        None => store.first_year(),
    }
}
