use crate::{Kind, Ledger, Place, Result};

impl Ledger {
    /// 名前から見当を付けた、決算書の場所
    pub fn guess_place(&self, kind: Kind, name: &str) -> Result<Place> {
        self.chart()?.guess_place(kind, name)
    }
}
