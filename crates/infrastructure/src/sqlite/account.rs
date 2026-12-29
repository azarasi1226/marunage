//! 勘定科目と、決算書の行。
use super::{SqliteLedger, added_id, broken, read_id, setting_log::log, storage};
use domain::{
    Account, AccountId, AccountName, AccountRepository, Error, Kind, NewAccount, Place, Result, Role, Statement,
};
use rusqlite::{Connection, ErrorCode, OptionalExtension, Row, params};

fn read_kind(r: &Row, i: usize) -> rusqlite::Result<Kind> {
    Ok(match r.get_ref(i)?.as_str()? {
        "asset" => Kind::Asset,
        "liability" => Kind::Liability,
        "equity" => Kind::Equity,
        "revenue" => Kind::Revenue,
        _ => Kind::Expense,
    })
}

pub(super) fn read_role(r: &Row, i: usize) -> rusqlite::Result<Option<Role>> {
    Ok(match r.get_ref(i)?.as_str_or_null()? {
        Some("owner_draw") => Some(Role::OwnerDraw),
        Some("owner_loan") => Some(Role::OwnerLoan),
        Some("capital") => Some(Role::Capital),
        Some("stock") => Some(Role::Stock),
        Some("opening_stock") => Some(Role::OpeningStock),
        Some("closing_stock") => Some(Role::ClosingStock),
        _ => None,
    })
}

fn kind_text(kind: Kind) -> &'static str {
    match kind {
        Kind::Asset => "asset",
        Kind::Liability => "liability",
        Kind::Equity => "equity",
        Kind::Revenue => "revenue",
        Kind::Expense => "expense",
    }
}

/// 設定の履歴に残す形
fn snapshot(db: &Connection, id: AccountId) -> Result<Option<String>> {
    db.query_row(
        "SELECT json_object('name', name, 'reading', reading, 'kind', kind,
                            'statement_line_id', statement_line_id, 'is_active', is_active)
           FROM accounts WHERE id=?",
        [id.get()],
        |r| r.get(0),
    )
    .optional()
    .map_err(storage)
}

impl AccountRepository for SqliteLedger {
    fn accounts(&self) -> Result<Vec<Account>> {
        let read = || {
            self.db
                .prepare_cached(
                    "SELECT id, name, reading, kind, statement_line_id, is_own, system_code, is_active
                       FROM accounts ORDER BY sort_order, id",
                )?
                .query_map([], |r| {
                    Ok(Account {
                        id: read_id(r, 0, AccountId::new)?,
                        name: AccountName::new(&r.get::<_, String>(1)?).map_err(broken)?,
                        reading: r.get(2)?,
                        kind: read_kind(r, 3)?,
                        place: r.get(4)?,
                        own: r.get(5)?,
                        role: read_role(r, 6)?,
                        shown: r.get(7)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
        };
        read().map_err(storage)
    }

    fn places(&self) -> Result<Vec<Place>> {
        let read = || {
            self.db
                .prepare_cached(
                    "SELECT l.id, l.statement, p.name, l.name,
                            EXISTS (SELECT 1 FROM statement_lines c WHERE c.parent_id = l.id)
                       FROM statement_lines l LEFT JOIN statement_lines p ON p.id = l.parent_id ORDER BY l.sort_order",
                )?
                .query_map([], |r| {
                    let profit = r.get_ref(1)?.as_str()? == "pl";
                    let (parent, name): (Option<String>, String) = (r.get(2)?, r.get(3)?);
                    // 中に行を持つものは、用紙の部分
                    let (section, name) = if r.get(4)? { (Some(name), None) } else { (parent, Some(name)) };
                    let statement = if profit { Statement::Profit } else { Statement::Balance };
                    Ok(Place { id: r.get(0)?, statement, section, name })
                })?
                .collect::<rusqlite::Result<_>>()
        };
        read().map_err(storage)
    }

    fn add_account(&mut self, a: &NewAccount) -> Result<AccountId> {
        let tx = self.begin()?;
        // 同じ分類の最後に足す。事業主貸などは、その後ろのまま
        tx.execute(
            "INSERT INTO accounts (name, reading, kind, statement_line_id, is_active, is_own, sort_order)
             SELECT ?1, '', ?2, ?3, ?4, 1, MAX(sort_order) + 1 FROM accounts WHERE kind=?2 AND (system_code IS NULL OR system_code <> 'owner_draw')",
            params![a.name.as_str(), kind_text(a.kind), a.place, a.shown],
        )
        .map_err(storage)?;
        let id = added_id(&tx, AccountId::new)?;
        log(&tx, "accounts", &id.to_string(), None, snapshot(&tx, id)?)?;
        tx.commit().map_err(storage)?;
        Ok(id)
    }

    fn save_account(&mut self, a: &Account) -> Result<()> {
        let tx = self.begin()?;
        let before = snapshot(&tx, a.id)?.ok_or(Error::UnknownAccount)?;
        tx.execute(
            "UPDATE accounts SET name=?, reading=?, statement_line_id=?, is_active=? WHERE id=?",
            params![a.name.as_str(), a.reading, a.place, a.shown, a.id.get()],
        )
        .map_err(storage)?;
        log(&tx, "accounts", &a.id.to_string(), Some(before), snapshot(&tx, a.id)?)?;
        tx.commit().map_err(storage)
    }

    fn delete_account(&mut self, id: AccountId) -> Result<()> {
        let tx = self.begin()?;
        let before = snapshot(&tx, id)?.ok_or(Error::UnknownAccount)?;
        tx.execute("DELETE FROM business_ratios WHERE account_id=?", [id.get()]).map_err(storage)?;
        // 仕訳や下書きが指していれば、データベースが止める
        tx.execute("DELETE FROM accounts WHERE id=?", [id.get()]).map_err(|e| match e.sqlite_error_code() {
            Some(ErrorCode::ConstraintViolation) => Error::AccountInUse,
            _ => storage(e),
        })?;
        log(&tx, "accounts", &id.to_string(), Some(before), None)?;
        tx.commit().map_err(storage)
    }
}
