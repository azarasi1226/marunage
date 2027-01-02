//! 帳簿のファイルの形。新しい帳簿を作り、古い形の帳簿は今の形に直す。
use super::{account::put_standards, storage};
use domain::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};

/// 新しい帳簿の形。いつも今の版にしておく
const INIT: &str = include_str!("../../migrations/init.sql");
/// 直して開ける、一番古い版
const OLDEST: usize = 24;
/// 前の版を1つずつ新しくする変更。形を変えるときは、`INIT` を直し、ここにも足し、前の版の帳簿を開くテストも足す
const LATER: &[&str] = &[
    include_str!("../../migrations/0025_standard_accounts.sql"),
    include_str!("../../migrations/0026_same_receipts.sql"),
    include_str!("../../migrations/0027_closed_years.sql"),
    include_str!("../../migrations/0028_undo_reject.sql"),
    include_str!("../../migrations/0029_distinct_drafts.sql"),
];

const LATEST: usize = OLDEST + LATER.len();

/// 帳簿の版。まだ何も入っていなければ0
fn version(db: &Connection) -> Result<usize> {
    let done: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(storage)?;
    Ok(usize::try_from(done).unwrap_or(usize::MAX))
}

/// 今の形にするために、順に実行するもの
fn steps(done: usize) -> Result<Vec<&'static str>> {
    match done {
        0 => Ok(vec![INIT]),
        OLDEST..=LATEST => Ok(LATER[done - OLDEST..].to_vec()),
        _ if done > LATEST => Err(Error::Storage("帳簿が、このソフトより新しい版で作られています".into())),
        _ => Err(Error::Storage("帳簿が古い版で作られているので、このソフトでは開けません".into())),
    }
}

/// まだ何も入っていない、新しいファイルか
pub(super) fn is_empty(db: &Connection) -> Result<bool> {
    Ok(version(db)? == 0)
}

/// 前からある帳簿の形を変えるなら、今の版を返す
pub(super) fn outdated(db: &Connection) -> Result<Option<usize>> {
    let done = version(db)?;
    Ok((done != 0 && !steps(done)?.is_empty()).then_some(done))
}

/// 今の形にする。できなければ、何も変えない
pub(super) fn migrate(db: &mut Connection) -> Result<()> {
    // 表を作り直す間に、つながった行まで消えないように、その間だけ外す。外すのは、まとまりの外でしかできない
    db.pragma_update(None, "foreign_keys", false).map_err(storage)?;
    let done = update(db);
    db.pragma_update(None, "foreign_keys", true).map_err(storage)?;
    done
}

fn update(db: &mut Connection) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
    let steps = steps(version(&tx)?)?;
    if steps.is_empty() {
        return Ok(());
    }
    for sql in steps {
        tx.execute_batch(sql).map_err(storage)?;
    }
    put_standards(&tx).map_err(storage)?;
    let loose = tx.prepare("PRAGMA foreign_key_check").and_then(|mut q| q.exists([])).map_err(storage)?;
    if loose {
        return Err(Error::Storage("帳簿を新しい形にできませんでした。元の帳簿は変えていません".into()));
    }
    tx.pragma_update(None, "user_version", LATEST as i64).map_err(storage)?;
    tx.commit().map_err(storage)
}
