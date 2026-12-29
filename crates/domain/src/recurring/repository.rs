use super::{RecurringKey, Watch};
use crate::Result;

pub trait WatchRepository {
    /// 何も決めていなければ、空の [`Watch`]
    fn watch(&self, key: &RecurringKey) -> Result<Watch>;
    /// 行ごと出さないことにしたもの
    fn hidden(&self) -> Result<Vec<RecurringKey>>;
    fn set_watch(&mut self, key: &RecurringKey, watch: &Watch) -> Result<()>;
}
