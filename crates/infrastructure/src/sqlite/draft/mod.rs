//! 下書き。
use crate::sqlite::{
    broken,
    closing::closed_through,
    entry::{read_action, read_side},
    storage,
};
use domain::{Action, Amount, Date, Draft, DraftBody, DraftLine, Result, TWIN_DAYS, check_open};
use rusqlite::{Connection, OptionalExtension, Row};

mod pending;
mod repository;

/// 承認待ちでなければ `None`
fn read_draft(db: &Connection, id: i64) -> Result<Option<Draft>> {
    let through = closed_through(db)?;
    read(db, id, through).optional().map_err(storage)
}

fn read(db: &Connection, id: i64, through: Option<u16>) -> rusqlite::Result<Draft> {
    let (action, target, date, summary, partner, reason, latest, old) = db
        .prepare_cached(
            "SELECT action, entry_no, base_rev, date, summary, partner, reason,
                    (SELECT rev FROM current_entries c WHERE c.entry_no = d.entry_no),
                    (SELECT date FROM current_entries c WHERE c.entry_no = d.entry_no)
               FROM drafts d WHERE id=? AND status='pending'",
        )?
        .query_row([id], |r| {
            let target = r.get::<_, Option<i64>>(1)?.zip(r.get::<_, Option<i64>>(2)?);
            let text = |i| Ok::<_, rusqlite::Error>(r.get::<_, Option<String>>(i)?.unwrap_or_default());
            let latest: Option<i64> = r.get(7)?;
            Ok((read_action(r, 0)?, target, read_date(r, 3)?, text(4)?, text(5)?, r.get(6)?, latest, read_date(r, 8)?))
        })?;
    let body = if action == Action::Delete {
        None
    } else {
        let lines = db
            .prepare_cached("SELECT side, account_id, amount FROM draft_lines WHERE draft_id=? ORDER BY line_no")?
            .query_map([id], |r| {
                let amount = r.get::<_, Option<i64>>(2)?.map(Amount::new).transpose().map_err(broken)?;
                Ok(DraftLine { side: read_side(r, 0)?, account_id: r.get::<_, Option<i64>>(1)?.unwrap_or(0), amount })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Some(DraftBody { date, summary, partner, lines })
    };
    let twin = match action {
        Action::Create => twin(db, id)?.map_or_else(|| receipt_twin(db, id), |no| Ok(Some(no)))?,
        _ => None,
    };
    let years = [old, date].into_iter().flatten().map(Date::year);
    let closed = years.into_iter().find(|y| check_open(through, *y).is_err());
    Ok(Draft {
        id,
        action,
        target,
        body,
        reason,
        outdated: latest != target.map(|t| t.1),
        twin,
        private: private(db, id)?,
        closed,
    })
}

fn private(db: &Connection, id: i64) -> rusqlite::Result<bool> {
    let sql = "SELECT count(*) > 0 AND count(*) = sum(ifnull(a.system_code IN ('owner_draw','owner_loan'), 0))
                 FROM draft_lines l LEFT JOIN accounts a ON a.id = l.account_id WHERE l.draft_id=?";
    db.prepare_cached(sql)?.query_row([id], |r| Ok(r.get::<_, Option<bool>>(0)?.unwrap_or(false)))
}

/// 同じ口座から同じ向きに同じ金額が動き、日付の近い仕訳。
/// 1回の依頼に同じものが並ぶのは、わざとなので数えない
fn twin(db: &Connection, id: i64) -> rusqlite::Result<Option<i64>> {
    db.prepare_cached(
        "SELECT c.entry_no FROM drafts d
           JOIN draft_lines l ON l.draft_id = d.id
           JOIN accounts a ON a.id = l.account_id AND a.kind IN ('asset','liability','equity')
           JOIN entry_lines e ON e.account_id = l.account_id AND e.side = l.side AND e.amount = l.amount
           JOIN current_entries c ON c.entry_no = e.entry_no AND c.rev = e.rev AND c.kind = 'normal'
          WHERE d.id = ?1 AND d.settled = 0 AND abs(julianday(c.date) - julianday(d.date)) <= ?2
            AND NOT EXISTS (SELECT 1 FROM entry_revisions r JOIN drafts o ON o.id = r.draft_id
                             WHERE r.entry_no = c.entry_no AND o.change_set_id = d.change_set_id)
          ORDER BY abs(julianday(c.date) - julianday(d.date)), c.entry_no LIMIT 1",
    )?
    .query_row([id, TWIN_DAYS], |r| r.get(0))
    .optional()
}

/// 領収書と、同じ買い物の明細など。払ったところの科目が違っていても見つける。
/// カードの引き落としのような、経費ではない仕訳は数えない
fn receipt_twin(db: &Connection, id: i64) -> rusqlite::Result<Option<i64>> {
    db.prepare_cached(
        "WITH receipts AS (SELECT o.id FROM drafts o JOIN source_items i ON i.id = o.source_item_id
                             JOIN sources s ON s.id = i.source_id AND s.kind = 'receipt')
         SELECT c.entry_no FROM drafts d
           JOIN draft_lines l ON l.draft_id = d.id AND l.side = 'credit'
           JOIN accounts a ON a.id = l.account_id AND a.kind IN ('asset','liability','equity')
           JOIN entry_lines e ON e.amount = l.amount AND e.side = 'credit'
           JOIN accounts b ON b.id = e.account_id AND b.kind IN ('asset','liability','equity')
           JOIN current_entries c ON c.entry_no = e.entry_no AND c.rev = e.rev AND c.kind = 'normal'
          WHERE d.id = ?1 AND d.settled = 0 AND abs(julianday(c.date) - julianday(d.date)) <= ?2
            AND EXISTS (SELECT 1 FROM entry_lines x JOIN accounts k ON k.id = x.account_id AND k.kind = 'expense'
                         WHERE x.entry_no = c.entry_no AND x.rev = c.rev AND x.side = 'debit')
            AND (d.id IN receipts) <> EXISTS (SELECT 1 FROM entry_revisions r
                                               WHERE r.entry_no = c.entry_no AND r.draft_id IN receipts)
          ORDER BY abs(julianday(c.date) - julianday(d.date)), c.entry_no LIMIT 1",
    )?
    .query_row([id, TWIN_DAYS], |r| r.get(0))
    .optional()
}

fn read_date(r: &Row, i: usize) -> rusqlite::Result<Option<Date>> {
    r.get::<_, Option<String>>(i)?.map(|s| s.parse().map_err(broken)).transpose()
}
