//! 勘定科目。
use super::{SqliteLedger, added_id, broken, read_id, setting_log::log, storage};
use domain::{Account, AccountId, AccountName, AccountRepository, Error, Kind, NewAccount, Place, Result, Standard};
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

/// はじめからある科目か。空なら、自分で足した科目
pub(super) fn read_standard(r: &Row, i: usize) -> rusqlite::Result<Option<Standard>> {
    let Some(code) = r.get_ref(i)?.as_str_or_null()? else { return Ok(None) };
    Standard::from_code(code).map(Some).ok_or_else(|| broken(Error::UnknownAccount))
}

fn read_place(r: &Row, i: usize) -> rusqlite::Result<Place> {
    Place::from_code(r.get_ref(i)?.as_str()?).ok_or_else(|| broken(Error::BadPlace))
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
                            'place', place, 'is_active', is_active)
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
                    "SELECT id, name, reading, kind, place, standard, is_active
                       FROM accounts ORDER BY sort_order, id",
                )?
                .query_map([], |r| {
                    Ok(Account {
                        id: read_id(r, 0, AccountId::new)?,
                        name: AccountName::new(&r.get::<_, String>(1)?).map_err(broken)?,
                        reading: r.get(2)?,
                        kind: read_kind(r, 3)?,
                        place: read_place(r, 4)?,
                        standard: read_standard(r, 5)?,
                        shown: r.get(6)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
        };
        read().map_err(storage)
    }

    fn add_account(&mut self, a: &NewAccount) -> Result<AccountId> {
        let tx = self.begin()?;
        // 同じ分類の最後に足す。事業主貸などは、その後ろのまま
        tx.execute(
            "INSERT INTO accounts (name, kind, place, is_active, sort_order)
             SELECT ?1, ?2, ?3, ?4, MAX(sort_order) + 1 FROM accounts WHERE kind=?2 AND standard IS NOT ?5",
            params![a.name.as_str(), kind_text(a.kind), a.place.code(), a.shown, Standard::OwnerDraw.code()],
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
            "UPDATE accounts SET name=?, reading=?, place=?, is_active=? WHERE id=?",
            params![a.name.as_str(), a.reading, a.place.code(), a.shown, a.id.get()],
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

/// はじめからある科目を、domain の一覧に合わせる。足りない科目は足し、番号と「選ぶときに出すか」は変えない
pub(super) fn put_standards(db: &Connection) -> rusqlite::Result<()> {
    for (i, s) in Standard::ALL.iter().enumerate() {
        let nth = Standard::ALL[..i].iter().filter(|b| b.kind() == s.kind()).count() as i64 + 1;
        // 分類ごとに番号を空けておき、自分で足した科目を間に入れる。事業主貸は、いつも資産の最後
        let order = if *s == Standard::OwnerDraw { 1900 } else { kind_order(s.kind()) + nth * 10 };
        // 同じ名前の科目を自分で足していたら、名前を譲ってもらう
        db.execute(
            "UPDATE accounts SET name = name || CASE
               WHEN EXISTS (SELECT 1 FROM accounts WHERE name = ?1 || '(追加)') THEN '(追加' || id || ')'
               ELSE '(追加)' END
             WHERE name=?1 AND standard IS NOT ?2",
            [s.name(), s.code()],
        )?;
        db.execute(
            "INSERT INTO accounts (standard, name, reading, kind, place, is_active, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (standard) DO UPDATE SET name=?2, reading=?3, kind=?4, place=?5",
            params![s.code(), s.name(), s.reading(), kind_text(s.kind()), s.place().code(), s.shown(), order],
        )?;
    }
    Ok(())
}

fn kind_order(kind: Kind) -> i64 {
    match kind {
        Kind::Asset => 1000,
        Kind::Liability => 2000,
        Kind::Equity => 3000,
        Kind::Revenue => 4000,
        Kind::Expense => 5000,
    }
}
