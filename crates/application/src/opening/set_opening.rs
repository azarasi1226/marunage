use super::{Opening, blank};
use crate::{Action, Error, Kind, Ledger, NewRevision, Result, Role, Side, account::role_id, text::parse_amount};
use domain::{Amount, Date, EntryBody, Line};

impl Ledger {
    /// 使い始めの残高を決める。元入金は差額から計算する。空欄と0円の科目は除く
    pub fn set_opening(&mut self, input: &Opening) -> Result<()> {
        let accounts = self.repo.accounts()?;
        let mut lines: Vec<Line> = vec![];
        for (id, text) in &input.items {
            if blank(text) {
                continue;
            }
            let account = accounts.iter().find(|a| a.id == *id).ok_or(Error::UnknownAccount)?;
            let side = match (account.kind, account.role) {
                (Kind::Asset, None) => Side::Debit,
                (Kind::Liability, None) => Side::Credit,
                _ => return Err(Error::NotOpening),
            };
            if lines.iter().any(|l| l.account_id == *id) {
                return Err(Error::SameAccount(account.name.clone()));
            }
            lines.push(Line { side, account_id: *id, amount: parse_amount(text)? });
        }
        let old = self.repo.opening()?;
        if old.as_ref().map_or(0, |e| e.rev) != input.rev {
            return Err(Error::Conflict);
        }
        let deleted = old.as_ref().is_some_and(|e| e.action == Action::Delete);
        let body = if lines.is_empty() {
            None
        } else {
            let net: i64 =
                lines.iter().map(|l| if l.side == Side::Debit { l.amount.yen() } else { -l.amount.yen() }).sum();
            if net != 0 {
                let side = if net > 0 { Side::Credit } else { Side::Debit };
                let account_id = role_id(&accounts, Role::Capital)?;
                lines.push(Line { side, account_id, amount: Amount::new(net.abs())? });
            }
            Some(EntryBody::new(Date::new(input.year, 1, 1)?, "開始残高", "", lines)?)
        };
        let action = match (&old, &body) {
            (None, None) => return Ok(()),
            (Some(_), None) if deleted => return Ok(()),
            (_, None) => Action::Delete,
            (None, _) => Action::Create,
            _ if deleted => Action::Restore,
            _ => Action::Update,
        };
        let target = old.map(|e| (e.no, e.rev));
        self.repo.append(NewRevision { opening: true, target, action, body, reason: None }).map(|_| ())
    }
}
