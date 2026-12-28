use crate::Result;

pub trait OutsideChangesQueryService {
    /// ほかの接続が帳簿を変えるたびに変わる数
    fn outside_changes(&self) -> Result<i64>;
}

/// AIなどが帳簿のファイルを変えたかを、前の数と比べて知る
pub fn outside_changes(query: &dyn OutsideChangesQueryService) -> Result<i64> {
    query.outside_changes()
}
