use crate::{Entry, Result};

pub trait OpeningRepository {
    /// 一度も入れていなければ `None`
    fn opening(&self) -> Result<Option<Entry>>;
    /// 選んだ、使い始めの年。残高が1つもなくても残る。まだ選んでいなければ `None`
    fn chosen_start(&self) -> Result<Option<u16>>;
    fn choose_start(&mut self, year: u16) -> Result<()>;
}
