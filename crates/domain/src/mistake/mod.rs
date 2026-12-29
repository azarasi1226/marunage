//! 入力のミスかもしれないもの。表記ゆれと、二重登録。
use crate::{EntryNo, Happened, Rev};

mod distinct;
mod double;
mod repository;
mod typo;
pub use distinct::Distinct;
pub use double::{Double, find_doubles};
pub use repository::DistinctRepository;
pub use typo::{Typo, find_typos};

/// 帳簿にある1件。ミスを探す材料
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booked {
    pub no: EntryNo,
    /// 最新の版
    pub rev: Rev,
    pub item: Happened,
    /// 下書きから作ったなら、そのまとまり
    pub set: Option<i64>,
    /// 承認するときに、二重ではないと本人が決めたか
    pub settled: bool,
}
