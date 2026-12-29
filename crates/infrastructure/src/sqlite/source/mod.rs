//! 取り込んだ明細と領収書。
use domain::SourceKind;
use rusqlite::Row;

mod past_items;
mod repository;
mod sources;

fn read_kind(r: &Row, i: usize) -> rusqlite::Result<SourceKind> {
    Ok(match r.get_ref(i)?.as_str()? {
        "statement" => SourceKind::Statement,
        "bill" => SourceKind::Bill,
        _ => SourceKind::Receipt,
    })
}

fn kind_text(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::Statement => "statement",
        SourceKind::Bill => "bill",
        SourceKind::Receipt => "receipt",
    }
}

/// 明細の行 `i` を、もう下書きにしたか。全部却下したファイルでは、もう一度仕分けられるので偽になる
const DONE: &str = "(EXISTS (SELECT 1 FROM drafts d WHERE d.source_item_id = i.id) AND EXISTS (
    SELECT 1 FROM drafts d JOIN source_items o ON o.id = d.source_item_id WHERE o.source_id = i.source_id AND d.status <> 'rejected'))";
