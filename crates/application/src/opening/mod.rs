//! 使い始めの残高。
use crate::{EntryView, Result, text::half_width};

mod opening_capital;
mod saved_opening;
mod set_opening;
mod start_year;

/// 使い始めの残高。まだ入れていなければ `rev` は0で、`items` は空
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opening {
    /// 見ていた版。直すときにそのまま返す
    pub rev: i64,
    pub year: u16,
    /// 科目の番号と、打ったままの金額。元入金は入れない
    pub items: Vec<(i64, String)>,
}

pub trait OpeningRepository {
    /// 使い始めの残高の最新の版。消してあれば、消した版を返す
    fn opening(&self) -> Result<Option<EntryView>>;
}

pub(crate) fn blank(amount: &str) -> bool {
    matches!(half_width(amount).trim_end_matches('円'), "" | "0")
}
