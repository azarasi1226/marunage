//! 使い始めの残高。
use crate::{AccountId, ClosingRepository, Error, OpeningRepository, Result, Rev};
use domain::{Amount, Entry, StartYear, text::half_width};

mod open_years;
mod opening_capital;
mod saved_opening;
mod set_opening;
mod start_choices;
mod start_year;
pub(crate) use open_years::open_years;
pub(crate) use opening_capital::opening_capital;
pub(crate) use saved_opening::saved_opening;
pub(crate) use set_opening::set_opening;
pub(crate) use start_choices::start_choices;
pub use start_year::FirstYearQueryService;
pub(crate) use start_year::start_year;

/// 使い始めの残高。まだ入れていなければ `rev` は `None` で、`items` は空
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opening {
    /// 見ていた版。直すときにそのまま返す
    pub rev: Option<Rev>,
    pub year: u16,
    /// 科目の番号と、打ったままの金額。元入金は入れない。まだ選んでいない科目は `None`
    pub items: Vec<(Option<AccountId>, String)>,
}

/// 今の開始残高。消してあれば `None`
pub(crate) fn opening_entry(store: &(impl OpeningRepository + ?Sized)) -> Result<Option<Entry>> {
    Ok(store.opening()?.filter(|e| !e.deleted))
}

/// 使い始める年を変えるための、今のようす
fn start(store: &(impl OpeningRepository + FirstYearQueryService + ClosingRepository + ?Sized)) -> Result<StartYear> {
    Ok(StartYear { now: start_year(store)?, first: store.first_year()?, through: store.closed_through()? })
}

impl Opening {
    /// 空欄と0円の科目は除く
    fn read(&self) -> Result<Vec<(AccountId, Amount)>> {
        let blank = |amount: &str| matches!(half_width(amount).trim_end_matches('円'), "" | "0");
        self.items
            .iter()
            .filter(|i| !blank(&i.1))
            .map(|(id, text)| Ok((id.ok_or(Error::NoAccount)?, Amount::read(text)?)))
            .collect()
    }
}
