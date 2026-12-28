use super::chart;
use crate::{AccountRepository, Kind, Place, Result};

/// 自分で足した科目を載せられる場所。最初の1つが、ほかに当てはまらないときの場所
pub fn places_for(accounts: &dyn AccountRepository, kind: Kind) -> Result<Vec<Place>> {
    Ok(chart(accounts)?.places_for(kind))
}
