use super::read_draft;
use crate::sqlite::{
    SqliteLedger,
    entry::{COLUMNS, views},
    storage,
};
use application::{DraftSet, DraftView, EntryView, PendingQueryService};
use domain::Result;
use rusqlite::Connection;

impl PendingQueryService for SqliteLedger {
    fn pending(&self) -> Result<Vec<DraftSet>> {
        // 途中でほかから変更されても、1つの時点の内容を返す
        let tx = self.db.unchecked_transaction().map_err(storage)?;
        let mut sets = tx
            .prepare_cached(
                "SELECT id, title, created_by, created_at FROM change_sets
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
        for set in &mut sets {
            let ids = tx
                .prepare_cached("SELECT id FROM drafts WHERE change_set_id=? AND status='pending' ORDER BY id")
                .and_then(|mut st| st.query_map([set.id], |r| r.get(0))?.collect::<rusqlite::Result<Vec<i64>>>())
                .map_err(storage)?;
            for id in ids {
                if let Some(draft) = read_draft(&tx, id)? {
                    let before = before(&tx, draft.target).map_err(storage)?;
                    set.drafts.push(DraftView { draft, before });
                }
            }
        }
        Ok(sets)
    }
}

/// 案を作るときに見ていた、変更前の版
fn before(db: &Connection, target: Option<(i64, i64)>) -> rusqlite::Result<Option<EntryView>> {
    let Some((no, rev)) = target else { return Ok(None) };
    let sql = format!("SELECT {COLUMNS} FROM entry_revisions WHERE entry_no=? AND rev=?");
    Ok(views(db, &sql, [no, rev])?.pop())
}
