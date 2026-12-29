use super::{YEAR, read_draft};
use crate::sqlite::{
    SqliteLedger,
    entry::{COLUMNS, views},
    storage,
};
use application::{DraftSet, DraftView, EntryView, LineView, PendingQueryService};
use domain::{AccountRepository, Amount, Result};
use rusqlite::Connection;
use std::collections::HashMap;

impl PendingQueryService for SqliteLedger {
    fn pending(&self) -> Result<Vec<DraftSet>> {
        // 途中でほかから変更されても、1つの時点の内容を返す
        let tx = self.db.unchecked_transaction().map_err(storage)?;
        let mut sets = tx
            .prepare_cached(
                "SELECT id, title, created_by, strftime('%Y-%m-%d %H:%M', created_at, 'localtime') FROM change_sets
                  WHERE id IN (SELECT change_set_id FROM drafts WHERE status='pending') ORDER BY id",
            )
            .and_then(|mut st| {
                st.query_map([], |r| {
                    let (id, title, created_by, created_at) = (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?);
                    Ok(DraftSet { id, title, created_by, created_at, drafts: vec![] })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
            })
            .map_err(storage)?;
        let names: HashMap<i64, String> = self.accounts()?.into_iter().map(|a| (a.id, a.name.to_string())).collect();
        for set in &mut sets {
            let ids = tx
                .prepare_cached(&format!(
                    "SELECT d.id, {YEAR} FROM drafts d JOIN change_sets s ON s.id = d.change_set_id
                      WHERE s.id=? AND d.status='pending' ORDER BY d.id"
                ))
                .and_then(|mut st| {
                    st.query_map([set.id], |r| Ok((r.get(0)?, r.get(1)?)))?
                        .collect::<rusqlite::Result<Vec<(i64, u16)>>>()
                })
                .map_err(storage)?;
            for (id, year) in ids {
                if let Some(draft) = read_draft(&tx, id)? {
                    let mut before = before(&tx, draft.target).map_err(storage)?;
                    let mut twin = twin(&tx, draft.twin).map_err(storage)?;
                    // 科目の名前が変わっただけのときに、変更に見えないようにする
                    for l in before.iter_mut().chain(&mut twin).flat_map(|b| &mut b.lines) {
                        if let Some(name) = names.get(&l.account_id) {
                            l.account_name.clone_from(name);
                        }
                    }
                    let lines = match (&draft.body, &before) {
                        (Some(body), _) => body
                            .lines
                            .iter()
                            .map(|l| LineView {
                                side: l.side,
                                account_id: l.account_id,
                                account_name: names.get(&l.account_id).cloned().unwrap_or_default(),
                                amount: l.amount.map_or(0, Amount::yen),
                            })
                            .collect(),
                        (None, Some(before)) => before.lines.clone(),
                        _ => vec![],
                    };
                    set.drafts.push(DraftView {
                        year,
                        paper: paper(&tx, id).map_err(storage)?,
                        draft,
                        before,
                        twin,
                        lines,
                    });
                }
            }
        }
        Ok(sets)
    }
}

fn paper(db: &Connection, id: i64) -> rusqlite::Result<Option<String>> {
    let sql = "SELECT (SELECT s.path FROM source_items i JOIN sources s ON s.id = i.source_id
                        WHERE i.id = d.source_item_id AND s.kind='receipt') FROM drafts d WHERE d.id=?";
    db.prepare_cached(sql)?.query_row([id], |r| r.get(0))
}

/// 二重かもしれない仕訳の、今の内容
fn twin(db: &Connection, no: Option<i64>) -> rusqlite::Result<Option<EntryView>> {
    let Some(no) = no else { return Ok(None) };
    Ok(views(db, &format!("SELECT {COLUMNS} FROM current_entries WHERE entry_no=?"), [no])?.pop())
}

/// 案を作るときに見ていた、変更前の版
fn before(db: &Connection, target: Option<(i64, i64)>) -> rusqlite::Result<Option<EntryView>> {
    let Some((no, rev)) = target else { return Ok(None) };
    let sql = format!("SELECT {COLUMNS} FROM entry_revisions WHERE entry_no=? AND rev=?");
    Ok(views(db, &sql, [no, rev])?.pop())
}
