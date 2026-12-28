//! 下書き。AIが案を作り、人が承認すると仕訳になる。
use crate::{EntryInput, Result};
use domain::{Amount, Date, DraftBody, DraftLine, text::half_width};

mod approve;
mod edit_draft;
mod pending;
mod propose;
mod reject;
mod view;
pub use pending::PendingQueryService;
pub use propose::{DraftInput, Proposal};
pub use view::{DraftSet, DraftView};

/// 空欄は空欄のまま残し、入っているものだけを読む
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
    Ok(DraftBody {
        date: filled(&input.date).then(|| Date::read(&input.date, year)).transpose()?,
        summary: input.summary.trim().to_owned(),
        partner: input.partner.trim().to_owned(),
        lines,
    })
}
