//! 下書き。
use crate::sqlite::{
    account::read_standard,
    broken,
    entry::{read_action, read_side},
    read_date, read_id, read_id_or_none, read_text, storage,
};
use domain::{
    AccountId, Action, Amount, Draft, DraftBody, DraftLine, EntryNo, Error, Partner, Reason, Result, Rev, Standard,
    Summary, TWIN_DAYS,
};
use rusqlite::{Connection, OptionalExtension};

mod pending;
mod repository;

/// 下書き `d` がどの年の分か。日付がなければ直す仕訳の年、それもなければ依頼 `s` の年
const YEAR: &str = "CAST(substr(ifnull(ifnull(d.date,
    (SELECT r.date FROM entry_revisions r WHERE r.entry_no = d.entry_no AND r.rev = d.base_rev)), s.year), 1, 4) AS INTEGER)";

/// 承認待ちでなければ `None`
fn read_draft(db: &Connection, id: i64) -> Result<Option<Draft>> {
    read(db, id).optional().map_err(storage)
}

fn read(db: &Connection, id: i64) -> rusqlite::Result<Draft> {
    let (action, target, date, summary, partner, reason) = db
        .prepare_cached(
            "SELECT action, entry_no, base_rev, date, summary, partner, reason
               FROM drafts WHERE id=? AND status='pending'",
        )?
        .query_row([id], |r| {
            let target = read_id_or_none(r, 1, EntryNo::new)?.zip(read_id_or_none(r, 2, Rev::new)?);
            let summary = Summary::cut(&read_text(r, 4)?);
            let partner = Partner::cut(&read_text(r, 5)?);
            let reason = Reason::cut(&read_text(r, 6)?).ok_or_else(|| broken(Error::EmptyReason))?;
            Ok((read_action(r, 0)?, target, read_date(r, 3)?, summary, partner, reason))
        })?;
    let body = if action == Action::Delete {
        None
    } else {
        let lines = db
            .prepare_cached("SELECT side, account_id, amount FROM draft_lines WHERE draft_id=? ORDER BY line_no")?
            .query_map([id], |r| {
                let amount = r.get::<_, Option<i64>>(2)?.map(Amount::new).transpose().map_err(broken)?;
                Ok(DraftLine { side: read_side(r, 0)?, account_id: read_id_or_none(r, 1, AccountId::new)?, amount })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Some(DraftBody { date, summary, partner, lines })
    };
    let twin = if action == Action::Create { any_twin(db, id)? } else { None };
    Ok(Draft { id, action, target, body, reason, twin, private: private(db, id)?, copies: copies(db, id)? })
}

/// もう登録済みかもしれない仕訳
fn any_twin(db: &Connection, id: i64) -> rusqlite::Result<Option<EntryNo>> {
    for find in [twin, receipt_twin, copy_twin] {
        if let Some(no) = find(db, id)? {
            return Ok(Some(no));
        }
    }
    Ok(None)
}

/// 領収書から作った下書きの、日付と合計。借方に空いた金額があれば、貸方の合計。両方そろったものだけ
const RECEIPTS: &str = "receipts AS (
    SELECT o.id, o.change_set_id, o.status, o.apart, o.date, t.total FROM drafts o
      JOIN source_items i ON i.id = o.source_item_id
      JOIN sources s ON s.id = i.source_id AND s.kind = 'receipt'
      JOIN (SELECT draft_id, ifnull(
              CASE WHEN sum(side = 'debit' AND amount IS NULL) = 0 THEN nullif(sum(iif(side = 'debit', amount, 0)), 0) END,
              CASE WHEN sum(side = 'credit' AND amount IS NULL) = 0 THEN nullif(sum(iif(side = 'credit', amount, 0)), 0) END) total
              FROM draft_lines WHERE draft_id IN (SELECT id FROM drafts WHERE change_set_id = (SELECT change_set_id FROM drafts WHERE id = ?1))
             GROUP BY draft_id) t ON t.draft_id = o.id
     WHERE o.date IS NOT NULL AND t.total IS NOT NULL)";

/// 同じまとまりにある、日付と合計が同じほかの領収書。全部入れると決めたものどうしは除く。
/// 先にほかのことを確かめるものは、それが済んでから数える
fn copies(db: &Connection, id: i64) -> rusqlite::Result<Vec<i64>> {
    let same: Vec<(i64, bool)> = db
        .prepare_cached(&format!(
            "WITH {RECEIPTS}
             SELECT b.id, b.apart FROM receipts a
               JOIN receipts b ON b.date = a.date AND b.total = a.total AND b.status = 'pending'
              WHERE a.id = ?1 ORDER BY b.id"
        ))?
        .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    if same.iter().all(|(_, apart)| *apart) {
        return Ok(vec![]);
    }
    let mut others = vec![];
    for (other, _) in same.into_iter().filter(|(other, _)| *other != id) {
        if any_twin(db, other)?.is_none() && !private(db, other)? {
            others.push(other);
        }
    }
    Ok(others)
}

/// 同じまとまりの、日付と合計が同じ領収書を、先に承認した仕訳
fn copy_twin(db: &Connection, id: i64) -> rusqlite::Result<Option<EntryNo>> {
    db.prepare_cached(&format!(
        "WITH {RECEIPTS}
         SELECT c.entry_no FROM receipts a JOIN drafts d ON d.id = a.id AND d.settled = 0
           JOIN receipts b ON b.status = 'approved' AND NOT (a.apart AND b.apart)
           JOIN entry_revisions r ON r.draft_id = b.id
           JOIN current_entries c ON c.entry_no = r.entry_no AND c.date = a.date
          WHERE a.id = ?1 AND a.total = (SELECT sum(amount) FROM entry_lines e
                                          WHERE e.entry_no = c.entry_no AND e.rev = c.rev AND e.side = 'debit')
          ORDER BY c.entry_no LIMIT 1"
    ))?
    .query_row([id], |r| read_id(r, 0, EntryNo::new))
    .optional()
}

/// 事業のお金が動かない案か
fn private(db: &Connection, id: i64) -> rusqlite::Result<bool> {
    let sql = "SELECT a.standard FROM draft_lines l LEFT JOIN accounts a ON a.id = l.account_id WHERE l.draft_id=?";
    let standards: Vec<Option<Standard>> =
        db.prepare_cached(sql)?.query_map([id], |r| read_standard(r, 0))?.collect::<rusqlite::Result<_>>()?;
    Ok(!standards.is_empty() && standards.iter().all(|s| s.is_some_and(Standard::is_owner)))
}

/// 同じ口座から同じ向きに同じ金額が動き、日付の近い仕訳。
/// 1回の依頼に同じものが並ぶのは、わざとなので数えない
fn twin(db: &Connection, id: i64) -> rusqlite::Result<Option<EntryNo>> {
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
    .query_row([id, TWIN_DAYS], |r| read_id(r, 0, EntryNo::new))
    .optional()
}

/// 領収書と、同じ買い物の明細など。払ったところの科目が違っていても見つける。
/// カードの引き落としのような、経費ではない仕訳は数えない
fn receipt_twin(db: &Connection, id: i64) -> rusqlite::Result<Option<EntryNo>> {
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
    .query_row([id, TWIN_DAYS], |r| read_id(r, 0, EntryNo::new))
    .optional()
}
