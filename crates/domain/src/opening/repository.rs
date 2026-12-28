use crate::{Entry, Result};

pub trait OpeningRepository {
    /// 一度も入れていなければ `None`
    fn opening(&self) -> Result<Option<Entry>>;
}
