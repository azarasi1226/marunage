use crate::{Ratio, RatioRepository, Result};

pub fn ratios(ratios: &dyn RatioRepository, year: u16) -> Result<Vec<Ratio>> {
    Ok(ratios.ratios(year)?.into_iter().filter(|r| !r.1.is_full()).collect())
}
