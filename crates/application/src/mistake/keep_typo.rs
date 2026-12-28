use crate::{DistinctRepository, Result, Typo};

/// 似ているが別のものだと決める。`keep` が `false` なら取り消す
pub fn keep_typo(repository: &mut dyn DistinctRepository, typo: &Typo, keep: bool) -> Result<()> {
    let mut distinct = repository.distinct()?;
    distinct.keep_typo(typo, keep);
    repository.set_distinct(&distinct)
}
