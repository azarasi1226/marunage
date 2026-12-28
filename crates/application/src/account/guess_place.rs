use super::chart;
use crate::{AccountRepository, Kind, Place, Result};

/// 名前から見当を付けた、決算書の場所
pub fn guess_place(accounts: &dyn AccountRepository, kind: Kind, name: &str) -> Result<Place> {
    chart(accounts)?.guess_place(kind, name)
}
