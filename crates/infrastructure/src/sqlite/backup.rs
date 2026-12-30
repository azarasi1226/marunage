//! バックアップ。帳簿のファイルをそのまま写すと、書きかけのものが混じるので、SQLiteの機能で写す。
use super::{SqliteLedger, file_error, migrate::migrate, storage};
use application::{Backup, BackupStore, Result};
use domain::Error;
use rusqlite::{Connection, OpenFlags, OptionalExtension, backup::Backup as Copy, params};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

/// 保存先のフォルダを残す、設定の名前
const FOLDER: &str = "backup_folder";

fn read(path: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)
}

fn copy(from: &Connection, to: &mut Connection) -> rusqlite::Result<()> {
    Copy::new(from, to)?.run_to_completion(1000, Duration::from_millis(50), None)
}

fn is_sound(db: &Connection) -> rusqlite::Result<bool> {
    let ok: String = db.query_row("PRAGMA integrity_check(1)", [], |r| r.get(0))?;
    let lost = db.query_row("PRAGMA foreign_key_check", [], |_| Ok(())).optional()?;
    Ok(ok == "ok" && lost.is_none())
}

/// 帳簿の全部を1つのファイルに写す。途中で止まっても、書きかけのファイルをその名前で残さない
pub(super) fn save(db: &Connection, path: &Path) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(file_error)?;
    }
    let part = path.with_extension("part");
    if part.exists() {
        fs::remove_file(&part).map_err(file_error)?;
    }
    let text = part.to_str().ok_or_else(|| Error::Storage("保存先の名前が読めません".into()))?;
    db.execute("VACUUM INTO ?", [text]).map_err(storage)?;
    if !read(&part).and_then(|copy| is_sound(&copy)).map_err(storage)? {
        return Err(Error::Storage("バックアップを確かめられませんでした".into()));
    }
    // ディスクに書き終えてから名前を付ける
    fs::OpenOptions::new().write(true).open(&part).and_then(|f| f.sync_all()).map_err(file_error)?;
    fs::rename(&part, path).map_err(file_error)
}

/// `marunage-20261228-153012.db`、自動なら `marunage-20261228-auto.db`
fn read_name(path: PathBuf) -> Option<Backup> {
    let name = path.file_name()?.to_str()?.strip_prefix("marunage-")?.strip_suffix(".db")?;
    let (day, time) = name.split_once('-')?;
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let auto = time == "auto";
    if !digits(day, 8) || !(auto || digits(time, 6)) {
        return None;
    }
    let day = format!("{}-{}-{}", &day[..4], &day[4..6], &day[6..]);
    let made_at = if auto { day } else { format!("{day} {}:{}:{}", &time[..2], &time[2..4], &time[4..]) };
    Some(Backup { made_at, auto, path })
}

impl SqliteLedger {
    /// ファイルが書かれた日時。`2026-12-28 15:30:12`
    fn written_at(&self, path: &Path) -> Option<String> {
        let time = fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        let sql = "SELECT datetime(?, 'unixepoch', 'localtime')";
        self.db.query_row(sql, [i64::try_from(time.as_secs()).ok()?], |r| r.get(0)).ok()
    }
}

impl BackupStore for SqliteLedger {
    fn backup_folder(&self) -> Result<PathBuf> {
        Ok(self.preference(FOLDER)?.map_or_else(|| self.backup_folder.clone(), PathBuf::from))
    }

    fn set_backup_folder(&mut self, folder: &Path) -> Result<()> {
        // 初めの場所のままなら残さない。ほかのPCに戻したとき、そのPCの初めの場所を使う
        if folder == self.backup_folder {
            return self.clear_preference(FOLDER);
        }
        let text = folder.to_str().ok_or_else(|| Error::Storage("フォルダの名前が読めません".into()))?;
        self.set_preference(FOLDER, text)
    }

    fn changed(&self) -> bool {
        self.db.total_changes() != self.opened_at
    }

    fn save_backup(&self, auto: bool) -> Result<()> {
        let form = if auto { "marunage-%Y%m%d-auto.db" } else { "marunage-%Y%m%d-%H%M%S.db" };
        let folder = self.backup_folder()?;
        // 同じ秒に取ったものがあれば、上書きせずに1秒ずつずらす
        for later in 0.. {
            let sql = "SELECT strftime(?, 'now', 'localtime', ? || ' seconds')";
            let name: String = self.db.query_row(sql, params![form, later], |r| r.get(0)).map_err(storage)?;
            let path = folder.join(name);
            if auto || !path.exists() {
                return save(&self.db, &path);
            }
        }
        unreachable!("空いている時刻は必ずある")
    }

    fn backups(&self) -> Result<Vec<Backup>> {
        let files = match fs::read_dir(self.backup_folder()?) {
            Ok(files) => files,
            // まだ一度も保存していない
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(file_error(e)),
        };
        let mut list: Vec<_> = files.filter_map(|f| read_name(f.ok()?.path())).collect();
        for backup in list.iter_mut().filter(|b| b.auto) {
            // 別の日なら、写したときなどに変わった時刻なので使わない
            if let Some(at) = self.written_at(&backup.path).filter(|at| at.starts_with(&backup.made_at)) {
                backup.made_at = at;
            }
        }
        list.sort_by(|a, b| b.made_at.cmp(&a.made_at));
        Ok(list)
    }

    fn delete_backup(&self, backup: &Backup) -> Result<()> {
        fs::remove_file(&backup.path).map_err(file_error)
    }

    fn restore_backup(&mut self, file: &Path) -> Result<()> {
        // メモリーの中で、この版の形にそろえて確かめてから、帳簿に写す
        let mut db = Connection::open_in_memory().map_err(storage)?;
        let bad = |_| Error::BadBackup;
        read(file).and_then(|from| copy(&from, &mut db)).map_err(bad)?;
        let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(bad)?;
        let ours = db.query_row("SELECT COUNT(*) FROM entry_revisions", [], |_| Ok(())).is_ok();
        if version == 0 || !ours || !is_sound(&db).map_err(bad)? {
            return Err(Error::BadBackup);
        }
        migrate(&mut db)?;
        copy(&db, &mut self.db).map_err(storage)
    }
}
