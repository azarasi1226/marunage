use super::Source;
use crate::Result;

pub trait SourceRepository {
    fn find_source(&self, id: i64) -> Result<Source>;
    /// 中身の照合値が同じもの
    fn same_source(&self, digest: &str) -> Result<Option<Source>>;
    fn save_source(&mut self, source: &Source) -> Result<i64>;
    /// まだ仕分けていないものを、一覧から外す
    fn delete_source(&mut self, id: i64) -> Result<()>;
}
