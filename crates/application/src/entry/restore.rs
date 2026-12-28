use super::{Action, LineView};
use crate::{Error, Ledger, Result};
use domain::{Amount, DomainError, EntryBody, Line};

impl Ledger {
    /// 消した仕訳を、消す前の内容で戻す
    pub fn restore(&mut self, no: i64) -> Result<()> {
        let history = self.repo.history(no)?;
        let [.., last, deleted] = &history[..] else { return Err(Error::NotFound) };
        if deleted.action != Action::Delete {
            return Err(Error::Conflict);
        }
        let line = |l: &LineView| Ok(Line { side: l.side, account_id: l.account_id, amount: Amount::new(l.amount)? });
        let lines = last.lines.iter().map(line).collect::<std::result::Result<Vec<_>, DomainError>>()?;
        let body = EntryBody::new(last.date.parse()?, &last.summary, &last.partner, lines)?;
        self.change(no, deleted.rev, Action::Restore, Some(body), "")
    }
}
