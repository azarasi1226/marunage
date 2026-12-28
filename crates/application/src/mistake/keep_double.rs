use crate::{DistinctRepository, Double, Result};

/// どれも別の支払いだと決める。`keep` が `false` なら取り消す
pub fn keep_double(repository: &mut dyn DistinctRepository, double: &Double, keep: bool) -> Result<()> {
    let mut distinct = repository.distinct()?;
    distinct.keep_double(double, keep);
    repository.set_distinct(&distinct)
}
