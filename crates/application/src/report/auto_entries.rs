use super::AutoEntryView;
use crate::{LineView, Result};
use domain::{AutoLine, Year, find_account};

/// 自動の仕訳に、科目の名前を付ける
pub(crate) fn auto_entries(y: &Year, year: u16) -> Result<Vec<AutoEntryView>> {
    let line = |l: AutoLine| {
        let account_name = find_account(&y.accounts, l.account_id)?.name.to_string();
        Ok(LineView { side: l.side, account_id: l.account_id, account_name, amount: l.amount })
    };
    let entries = y.auto(year)?.into_iter().map(|e| {
        let lines = e.lines.into_iter().map(line).collect::<Result<_>>()?;
        Ok(AutoEntryView { kind: e.kind, date: e.date, lines, share: e.share })
    });
    entries.collect()
}
