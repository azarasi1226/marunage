use super::Distinct;
use crate::Result;

pub trait DistinctRepository {
    fn distinct(&self) -> Result<Distinct>;
    fn set_distinct(&mut self, distinct: &Distinct) -> Result<()>;
}
