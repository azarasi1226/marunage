use crate::{AccountRepository, ClosingRepository, DistinctRepository, Double, Result, Typo, account::accounts_label};
use domain::{Booked, find_doubles, find_typos};

pub trait BookedQueryService {
    /// `from` 年から `to` 年までの、今ある仕訳。日付の順。使い始めの残高は含めない
    fn booked(&self, from: u16, to: u16) -> Result<Vec<Booked>>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypoView {
    pub typo: Typo,
    /// 前の同じところ、違うところ(少ないほう、多いほう)、後ろの同じところ
    pub parts: [String; 4],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoubleView {
    pub double: Double,
    /// 「水道光熱費 / 普通預金」の形。どの仕訳も同じ
    pub accounts: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mistakes {
    pub typos: Vec<TypoView>,
    pub doubles: Vec<DoubleView>,
    /// 「このままでいい」と決めた表記ゆれ。仕訳は入っていない
    pub kept_typos: Vec<Typo>,
    /// 「このままでいい」と決めた、その年の二重登録
    pub kept_doubles: Vec<Double>,
}

/// その年の、表記ゆれと二重登録。締めた年は直せないので、何も出さない
pub fn mistakes(
    store: &(impl BookedQueryService + AccountRepository + ClosingRepository + DistinctRepository + ?Sized),
    year: u16,
) -> Result<Mistakes> {
    if store.closed_through()?.is_some_and(|closed| year <= closed) {
        return Ok(Mistakes::default());
    }
    let (accounts, distinct) = (store.accounts()?, store.distinct()?);
    // 年が変わったばかりでも、前の年の書き方と比べる
    let booked = store.booked(year - 1, year)?;
    let kept_typos = distinct.typos(&booked);
    let typos = find_typos(&booked, year, &distinct);
    let of_year: Vec<Booked> = booked.into_iter().filter(|b| b.item.date.year() == year).collect();
    let view = |double: Double| {
        let item = &double.entries.first()?.item;
        Some(DoubleView { accounts: accounts_label(&accounts, &item.debits, &item.credits), double })
    };
    Ok(Mistakes {
        typos: typos.into_iter().map(|typo| TypoView { parts: typo.parts(), typo }).collect(),
        doubles: find_doubles(&of_year, &distinct).into_iter().filter_map(view).collect(),
        kept_typos,
        kept_doubles: distinct.doubles(&of_year),
    })
}
