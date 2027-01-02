//! 下書き。AIが案を作り、人が承認すると仕訳になる。
use crate::{ClosingRepository, EntryInput, Error, Result};
use domain::{Account, Amount, Date, DraftBody, DraftLine, Partner, Summary, check_open, text::half_width};
use std::ops::RangeInclusive;

mod approve;
mod choose_account;
mod edit_draft;
mod fill_amount;
mod fill_date;
mod fill_summary;
mod fix_draft;
mod keep_copies;
mod keep_one;
mod pending;
mod pending_in;
mod propose;
mod reject;
mod rename_drafts;
mod settle;
mod undo_reject;
mod view;
pub(crate) use approve::approve;
pub(crate) use choose_account::choose_account;
pub(crate) use edit_draft::edit_draft;
pub(crate) use fill_amount::fill_amount;
pub(crate) use fill_date::fill_date;
pub(crate) use fill_summary::fill_summary;
pub(crate) use fix_draft::fix_draft;
pub(crate) use keep_copies::keep_copies;
pub(crate) use keep_one::keep_one;
pub use pending::PendingQueryService;
pub(crate) use pending::pending;
pub(crate) use pending_in::pending_in;
pub(crate) use propose::propose;
pub use propose::{DraftInput, Proposal};
pub(crate) use reject::reject;
pub(crate) use rename_drafts::rename_drafts;
pub(crate) use settle::settle;
pub(crate) use undo_reject::undo_reject;
pub use view::{DraftSet, DraftView};

/// 締めた年と、`years` の外の年の日付は断る
fn check_date(store: &(impl ClosingRepository + ?Sized), date: Date, years: Option<RangeInclusive<u16>>) -> Result<()> {
    check_open(store.closed_through()?, date.year())?;
    match years.filter(|y| !y.contains(&date.year())) {
        Some(years) => Err(Error::DateOutOfReach(*years.start(), *years.end())),
        None => Ok(()),
    }
}

/// 空欄は空欄のまま残し、入っているものだけを読む。借方と貸方に同じ科目があれば断る
fn read_draft(year: u16, input: &EntryInput) -> Result<DraftBody> {
    let filled = |s: &str| !half_width(s).is_empty();
    let lines = input
        .lines
        .iter()
        .map(|l| {
            let amount = filled(&l.amount).then(|| Amount::read(&l.amount)).transpose()?;
            Ok(DraftLine { side: l.side, account_id: l.account_id, amount })
        })
        .collect::<Result<_>>()?;
    let body = DraftBody {
        date: filled(&input.date).then(|| Date::read(&input.date, year)).transpose()?,
        summary: Summary::read(&input.summary)?,
        partner: Partner::read(&input.partner)?,
        lines,
    };
    body.check_sides()?;
    Ok(body)
}

/// AIの案を読む。何で払ったか(受け取ったか)が空いていれば断り、ユーザーに聞かせる
fn read_ai_draft(accounts: &[Account], year: u16, input: &EntryInput) -> Result<DraftBody> {
    let body = read_draft(year, input)?;
    body.check_payment(accounts)?;
    Ok(body)
}
