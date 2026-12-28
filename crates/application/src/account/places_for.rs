use crate::{Kind, Ledger, Place, Result};

impl Ledger {
    /// 自分で足した科目を載せられる場所。最初の1つが、ほかに当てはまらないときの場所
    pub fn places_for(&self, kind: Kind) -> Result<Vec<Place>> {
        Ok(self.chart()?.places_for(kind))
    }
}
