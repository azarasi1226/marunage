//! 帳簿をSQLiteに保存する。
use application::{
    Account, Action, EntryView, Error, Kind, LedgerRepository, LineView, NewRevision, Result, Role, Side,
};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};
use std::{collections::HashMap, path::Path, time::Duration};

mod accounts;
mod books;
mod draft;

const MIGRATIONS: [&str; 5] = [
    include_str!("../migrations/0001_init.sql"),
    include_str!("../migrations/0002_accounts.sql"),
    include_str!("../migrations/0003_opening.sql"),
    include_str!("../migrations/0004_closings.sql"),
    include_str!("../migrations/0005_statement_lines.sql"),
];

pub struct SqliteLedger {
    db: Connection,
}

fn storage(e: rusqlite::Error) -> Error {
    Error::Storage(e.to_string())
}

impl SqliteLedger {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::Storage(e.to_string()))?;
        }
        let db = Connection::open(path).map_err(storage)?;
        db.pragma_update(None, "journal_mode", "WAL").map_err(storage)?;
        Self::setup(db)
    }
    pub fn in_memory() -> Result<Self> {
        Self::setup(Connection::open_in_memory().map_err(storage)?)
    }
    fn setup(mut db: Connection) -> Result<Self> {
        db.busy_timeout(Duration::from_secs(5)).map_err(storage)?;
        db.pragma_update(None, "foreign_keys", true).map_err(storage)?;
        migrate(&mut db)?;
        Ok(Self { db })
    }
}

fn read_side(r: &Row, i: usize) -> rusqlite::Result<Side> {
    Ok(if r.get_ref(i)?.as_str()? == "debit" { Side::Debit } else { Side::Credit })
}

fn side_text(side: Side) -> &'static str {
    if side == Side::Debit { "debit" } else { "credit" }
}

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
        _ => None,
    })
}

fn action_text(action: Action) -> &'static str {
    match action {
        Action::Create => "create",
        Action::Update => "update",
        Action::Delete => "delete",
        Action::Restore => "restore",
    }
}

fn read_action(r: &Row, i: usize) -> rusqlite::Result<Action> {
    Ok(match r.get_ref(i)?.as_str()? {
        "create" => Action::Create,
        "update" => Action::Update,
        "delete" => Action::Delete,
        _ => Action::Restore,
    })
}

fn lines(db: &Connection, no: i64, rev: i64) -> rusqlite::Result<Vec<LineView>> {
    let mut st = db.prepare_cached(
        "SELECT side, account_id, account_name, amount FROM entry_lines WHERE entry_no=? AND rev=? ORDER BY line_no",
    )?;
    st.query_map([no, rev], |r| {
        Ok(LineView { side: read_side(r, 0)?, account_id: r.get(1)?, account_name: r.get(2)?, amount: r.get(3)? })
    })?
    .collect()
}

fn views(db: &Connection, sql: &str, args: impl rusqlite::Params) -> rusqlite::Result<Vec<EntryView>> {
    let mut st = db.prepare_cached(sql)?;
    let mut views = st.query_map(args, view)?.collect::<rusqlite::Result<Vec<_>>>()?;
    for v in &mut views {
        v.lines = lines(db, v.no, v.rev)?;
    }
    Ok(views)
}

/// 済んだ番号を user_version に残し、続きだけを実行する
fn migrate(db: &mut Connection) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
    let done: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(storage)?;
    let done = usize::try_from(done).unwrap_or(usize::MAX);
    if done > MIGRATIONS.len() {
        return Err(Error::Storage("帳簿が、このソフトより新しい版で作られています".into()));
    }
    for sql in &MIGRATIONS[done..] {
        tx.execute_batch(sql).map_err(storage)?;
    }
    tx.pragma_update(None, "user_version", MIGRATIONS.len() as i64).map_err(storage)?;
    tx.commit().map_err(storage)
}

// 登録日時は世界時で保存し、このPCの時刻で返す
const COLUMNS: &str =
    "entry_no, rev, action, date, summary, partner, strftime('%Y-%m-%d %H:%M', recorded_at, 'localtime')";

fn view(r: &Row) -> rusqlite::Result<EntryView> {
    let text = |i| Ok::<_, rusqlite::Error>(r.get::<_, Option<String>>(i)?.unwrap_or_default());
    Ok(EntryView {
        no: r.get(0)?,
        rev: r.get(1)?,
        action: read_action(r, 2)?,
        date: text(3)?,
        summary: text(4)?,
        partner: text(5)?,
        recorded_at: r.get(6)?,
        lines: vec![],
    })
}

impl LedgerRepository for SqliteLedger {
    fn accounts(&self) -> Result<Vec<Account>> {
        let read = || {
            self.db
                .prepare_cached("SELECT id, name, kind, system_code, is_active, reading, statement_line_id, is_own FROM accounts ORDER BY sort_order, id")?
                .query_map([], |r| {
                    let (kind, role) = (read_kind(r, 2)?, read_role(r, 3)?);
                    Ok(Account {
                        id: r.get(0)?,
                        name: r.get(1)?,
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

    fn append(&mut self, new: NewRevision) -> Result<i64> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let no = write_revision(&tx, &new, None)?;
        tx.commit().map_err(storage)?;
        Ok(no)
    }

    fn current(&self, year: u16) -> Result<Vec<EntryView>> {
        let sql = format!(
            "SELECT {COLUMNS} FROM current_entries WHERE kind='normal' AND date BETWEEN ? AND ? ORDER BY date, entry_no"
        );
        let mut entries = views(&self.db, &sql, [format!("{year}-01-01"), format!("{year}-12-31")]).map_err(storage)?;
        // 版には登録したときの名前が残っている。一覧では今の名前にそろえる
        let names: HashMap<i64, String> = self.accounts()?.into_iter().map(|a| (a.id, a.name)).collect();
        for l in entries.iter_mut().flat_map(|e| &mut e.lines) {
            if let Some(name) = names.get(&l.account_id) {
                l.account_name.clone_from(name);
            }
        }
        Ok(entries)
    }

    fn opening(&self) -> Result<Option<EntryView>> {
        let sql = format!(
            "SELECT {COLUMNS} FROM entry_revisions
              WHERE entry_no=(SELECT no FROM entries WHERE kind='opening') ORDER BY rev DESC LIMIT 1"
        );
        Ok(views(&self.db, &sql, []).map_err(storage)?.pop())
    }

    fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        let sql = format!("SELECT {COLUMNS} FROM entry_revisions WHERE entry_no=? ORDER BY rev");
        views(&self.db, &sql, [no]).map_err(storage)
    }
}

/// 版を1つ足す。下書きから作るときは、その番号も残す
fn write_revision(tx: &Connection, new: &NewRevision, draft: Option<i64>) -> Result<i64> {
    let kind = if new.opening { "opening" } else { "normal" };
    let (no, rev) = match new.target {
        None => {
            tx.execute("INSERT INTO entries (kind) VALUES (?)", [kind]).map_err(storage)?;
            (tx.last_insert_rowid(), 1)
        }
        Some((no, base)) => {
            let latest: Option<i64> = tx
                .query_row(
                    "SELECT MAX(rev) FROM entry_revisions JOIN entries ON no=entry_no WHERE entry_no=? AND kind=?",
                    params![no, kind],
                    |r| r.get(0),
                )
                .map_err(storage)?;
            match latest {
                None => return Err(Error::NotFound),
                Some(l) if l != base => return Err(Error::Conflict),
                Some(l) => (no, l + 1),
            }
        }
    };
    // 締めた年には足せず、締めた年から動かすことも、消すこともできない
    let old: Option<u16> = tx
        .query_row(
            "SELECT CAST(substr(date, 1, 4) AS INTEGER) FROM entry_revisions
              WHERE entry_no=? AND date IS NOT NULL ORDER BY rev DESC LIMIT 1",
            [no],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage)?;
    for year in new.body.as_ref().map(|b| b.date().year()).into_iter().chain(old) {
        books::check_open(tx, year)?;
    }
    for (i, l) in new.body.iter().flat_map(|b| b.lines()).enumerate() {
        let name: String = tx
            .query_row("SELECT name FROM accounts WHERE id=?", [l.account_id], |r| r.get(0))
            .optional()
            .map_err(storage)?
            .ok_or(Error::UnknownAccount)?;
        tx.execute(
            "INSERT INTO entry_lines (entry_no, rev, line_no, side, account_id, account_name, amount) VALUES (?,?,?,?,?,?,?)",
            params![no, rev, i as i64 + 1, side_text(l.side), l.account_id, name, l.amount.yen()],
        )
        .map_err(storage)?;
    }
    let body = new.body.as_ref();
    tx.execute(
        "INSERT INTO entry_revisions (entry_no, rev, action, date, summary, partner, reason, draft_id, origin, recorded_by)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8, COALESCE(
           (SELECT iif(recurring_rule_id IS NULL, 'ai', 'rule') FROM drafts WHERE id=?8), 'human'), '本人')",
        params![
            no,
            rev,
            action_text(new.action),
            body.map(|b| b.date().to_string()),
            body.map(|b| b.summary()),
            body.and_then(|b| b.partner()),
            new.reason,
            draft
        ],
    )
    .map_err(storage)?;
    Ok(no)
}
