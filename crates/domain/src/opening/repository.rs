use crate::{Entry, Result};

pub trait OpeningRepository {
    /// 使い始めの残高の最新の版。消してあれば、消した版を返す
    fn opening(&self) -> Result<Option<Entry>>;
}
