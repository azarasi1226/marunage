//! 取り込んだ明細と領収書。
use domain::{SourceKind, SourceState};
use rusqlite::Row;

mod past_items;
mod repository;
mod sources;

fn read_kind(r: &Row, i: usize) -> rusqlite::Result<SourceKind> {
    Ok(if r.get_ref(i)?.as_str()? == "receipt" { SourceKind::Receipt } else { SourceKind::Csv })
}

/// 仕分けたか、下書きが残っているかから決める。[`STATE`] と組で使う
fn read_state(r: &Row, sorted: usize, live: usize) -> rusqlite::Result<SourceState> {
    Ok(match (r.get(sorted)?, r.get(live)?) {
        (false, _) => SourceState::Waiting,
        (true, true) => SourceState::Sorted,
        (true, false) => SourceState::Rejected,
    })
}

/// 仕分けたか、却下していない下書きがあるか
const STATE: &str = "s.sorted_at IS NOT NULL, EXISTS (
    SELECT 1 FROM drafts d JOIN source_items i ON i.id = d.source_item_id WHERE i.source_id = s.id AND d.status <> 'rejected')";
