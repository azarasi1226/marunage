use super::{RecurringKey, Watch};
use crate::Result;

pub trait WatchRepository {
    /// 何も決めていなければ、空の [`Watch`]
    fn watch(&self, key: &RecurringKey) -> Result<Watch>;
    fn set_watch(&mut self, key: &RecurringKey, watch: &Watch) -> Result<()>;
}
