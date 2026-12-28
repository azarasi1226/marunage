//! 勘定科目と、決算書の行。
use super::{SqliteLedger, broken, storage};
use domain::{Account, AccountName, AccountRepository, Error, Kind, Place, Result, Role, Statement};
use rusqlite::{Connection, ErrorCode, OptionalExtension, Row, TransactionBehavior, params};

fn read_kind(r: &Row, i: usize) -> rusqlite::Result<Kind> {
    Ok(match r.get_ref(i)?.as_str()? {
        "asset" => Kind::Asset,
        "liability" => Kind::Liability,
        "equity" => Kind::Equity,
        "revenue" => Kind::Revenue,
        _ => Kind::Expense,
    })
}

fn read_role(r: &Row, i: usize) -> rusqlite::Result<Option<Role>> {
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
fn snapshot(db: &Connection, id: i64) -> Result<Option<String>> {
    db.query_row(
        "SELECT json_object('name', name, 'reading', reading, 'kind', kind,
                            'statement_line_id', statement_line_id, 'is_active', is_active)
           FROM accounts WHERE id=?",
        [id],
        |r| r.get(0),
    )
    .optional()
    .map_err(storage)
}

fn log(db: &Connection, id: i64, before: Option<String>) -> Result<()> {
    let after = snapshot(db, id)?;
    if before != after {
        db.execute(
            "INSERT INTO setting_log (target, target_key, before_json, after_json) VALUES ('accounts',?,?,?)",
            params![id.to_string(), before, after],
        )
        .map_err(storage)?;
    }
    Ok(())
}

impl AccountRepository for SqliteLedger {
    fn accounts(&self) -> Result<Vec<Account>> {
        let read = || {
            self.db
                .prepare_cached("SELECT id, name, kind, system_code, is_active, reading, statement_line_id, is_own FROM accounts ORDER BY sort_order, id")?
                .query_map([], |r| {
                    let (kind, role) = (read_kind(r, 2)?, read_role(r, 3)?);
                    Ok(Account {
                        id: r.get(0)?,
                        name: AccountName::new(&r.get::<_, String>(1)?).map_err(broken)?,
                        reading: r.get(5)?,
                        kind,
                        place: r.get(6)?,
                        own: r.get(7)?,
                        role,
                        shown: r.get(4)?,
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

    fn save_account(&mut self, a: &Account) -> Result<i64> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let (id, before) = match a.id {
            0 => {
                // 同じ分類の最後に足す。事業主貸などは、その後ろのまま
                tx.execute(
                    "INSERT INTO accounts (name, reading, kind, statement_line_id, is_active, is_own, sort_order)
                     SELECT ?1, ?2, ?3, ?4, ?5, 1, MAX(sort_order) + 1 FROM accounts WHERE kind=?3 AND (system_code IS NULL OR system_code <> 'owner_draw')",
                    params![a.name.as_str(), a.reading, kind_text(a.kind), a.place, a.shown],
                )
                .map_err(storage)?;
                (tx.last_insert_rowid(), None)
            }
            id => {
                let before = snapshot(&tx, id)?.ok_or(Error::UnknownAccount)?;
                tx.execute(
                    "UPDATE accounts SET name=?, reading=?, statement_line_id=?, is_active=? WHERE id=?",
                    params![a.name.as_str(), a.reading, a.place, a.shown, id],
                )
                .map_err(storage)?;
                (id, Some(before))
            }
        };
        log(&tx, id, before)?;
        tx.commit().map_err(storage)?;
        Ok(id)
    }

    fn delete_account(&mut self, id: i64) -> Result<()> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let before = snapshot(&tx, id)?.ok_or(Error::UnknownAccount)?;
        tx.execute("DELETE FROM business_ratios WHERE account_id=?", [id]).map_err(storage)?;
        // 仕訳や下書きが指していれば、データベースが止める
        tx.execute("DELETE FROM accounts WHERE id=?", [id]).map_err(|e| match e.sqlite_error_code() {
            Some(ErrorCode::ConstraintViolation) => Error::AccountInUse,
            _ => storage(e),
        })?;
        log(&tx, id, Some(before))?;
        tx.commit().map_err(storage)
    }
}
