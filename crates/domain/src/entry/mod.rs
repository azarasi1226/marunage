//! 仕訳。
use crate::{EntryNo, Error, Result, Rev};

mod body;
mod line;
mod repository;
mod revision;
pub use body::EntryBody;
pub use line::{Line, Side};
pub use repository::EntryRepository;
pub use revision::{Action, Revision};

/// 帳簿に入っている仕訳
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub no: EntryNo,
    /// 最新の版
    pub rev: Rev,
    pub deleted: bool,
    /// 消してあれば、消す前の内容
    pub body: EntryBody,
}

impl Entry {
    /// 消した仕訳を、消す前の内容で戻す
    pub fn restore(self) -> Result<Revision> {
        if self.deleted { Ok(Revision::restore(self.no, self.rev, self.body)) } else { Err(Error::Conflict) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::sample::{account, no};
    use crate::{Amount, Date, Summary};

    #[test]
    fn only_deleted_entries_come_back() {
        let line = |side, id| Line::new(side, account(id), Amount::new(5).unwrap());
        let lines = vec![line(Side::Debit, 1), line(Side::Credit, 2)];
        let body =
            EntryBody::new(Date::new(2027, 6, 13).unwrap(), Summary::new("電気代").unwrap(), None, lines).unwrap();
        let entry = |deleted| Entry { no: no(7), rev: Rev::FIRST, deleted, body: body.clone() };
        assert_eq!(entry(false).restore(), Err(Error::Conflict));
        let back = entry(true).restore().unwrap();
        assert_eq!(
            (back.target, back.action, back.body),
            (Some((no(7), Rev::FIRST)), Action::Restore, Some(body.clone()))
        );
    }
}
