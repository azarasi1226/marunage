//! 帳簿のファイルの形。新しい帳簿を作り、古い形の帳簿は今の形に直す。
use super::storage;
use domain::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};

/// 新しい帳簿の形と、その版
const INIT: &str = include_str!("../../migrations/0024_init.sql");
const INIT_VERSION: usize = 24;
/// `INIT` にまとめる前の、最後の版と、そこからの直し方
const BEFORE: usize = 23;
const FROM_BEFORE: &str = include_str!("../../migrations/from_0023.sql");
/// `INIT` のあとの変更。形を変えるときは、ここに足す
const LATER: &[&str] = &[];

const LATEST: usize = INIT_VERSION + LATER.len();

/// 帳簿の版。まだ何も入っていなければ0
fn version(db: &Connection) -> Result<usize> {
    let done: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(storage)?;
    Ok(usize::try_from(done).unwrap_or(usize::MAX))
}

/// 今の形にするために、順に実行するもの
fn steps(done: usize) -> Result<Vec<&'static str>> {
    let first = match done {
        0 => Some(INIT),
        BEFORE => Some(FROM_BEFORE),
        INIT_VERSION..=LATEST => None,
        _ if done > LATEST => {
            return Err(Error::Storage("帳簿が、このソフトより新しい版で作られています".into()));
        }
        _ => return Err(Error::Storage("帳簿が古い版で作られているので、このソフトでは開けません".into())),
    };
    let later = LATER.iter().skip(done.saturating_sub(INIT_VERSION)).copied();
    Ok(first.into_iter().chain(later).collect())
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
    let loose = tx.prepare("PRAGMA foreign_key_check").and_then(|mut q| q.exists([])).map_err(storage)?;
    if loose {
        return Err(Error::Storage("帳簿を新しい形にできませんでした。元の帳簿は変えていません".into()));
    }
    tx.pragma_update(None, "user_version", LATEST as i64).map_err(storage)?;
    tx.commit().map_err(storage)
}
