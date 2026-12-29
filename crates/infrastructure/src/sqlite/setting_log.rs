//! 設定の履歴。
use super::storage;
use domain::Result;
use rusqlite::{Connection, params};

/// 変わったときだけ残す。`before` と `after` はJSONで、ないものは `None`
pub(super) fn log(
    db: &Connection,
    table: &str,
    key: &str,
    before: Option<String>,
    after: Option<String>,
) -> Result<()> {
    if before == after {
        return Ok(());
    }
    let sql = "INSERT INTO setting_log (target, target_key, before_json, after_json) VALUES (?,?,?,?)";
    db.execute(sql, params![table, key, before, after]).map(|_| ()).map_err(storage)
}
