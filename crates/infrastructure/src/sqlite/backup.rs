//! バックアップ。帳簿のファイルをそのまま写すと、書きかけのものが混じるので、SQLiteの機能で写す。
use super::{SqliteLedger, file_error, migrate::migrate, storage};
use application::{Backup, BackupStore, Glance, Result};
use domain::Error;
use rusqlite::{Connection, OpenFlags, OptionalExtension, backup::Backup as Copy};
use sha2::{Digest, Sha256};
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

/// 帳簿の全部を1つのファイルに書き出す。中身が同じ帳簿からは、いつも同じファイルができる
fn export(db: &Connection, path: &Path) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(file_error)?;
    }
    if path.exists() {
        fs::remove_file(path).map_err(file_error)?;
    }
    let text = path.to_str().ok_or_else(|| Error::Storage("保存先の名前が読めません".into()))?;
    db.execute("VACUUM INTO ?", [text]).map(|_| ()).map_err(storage)
}

/// 書きかけの名前のファイルを確かめ、終わってから本当の名前にする。途中で止まっても、半端なものをその名前で残さない
fn finish(part: &Path, path: &Path) -> Result<()> {
    if !read(part).and_then(|copy| is_sound(&copy)).map_err(storage)? {
        return Err(Error::Storage("バックアップを確かめられませんでした".into()));
    }
    // ディスクに書き終えてから名前を付ける
    fs::OpenOptions::new().write(true).open(part).and_then(|f| f.sync_all()).map_err(file_error)?;
    fs::rename(part, path).map_err(file_error)
}

/// 帳簿の全部を1つのファイルに保存する
fn save(db: &Connection, path: &Path) -> Result<()> {
    let part = path.with_extension("part");
    export(db, &part)?;
    finish(&part, path)
}

fn digest(path: &Path) -> Result<String> {
    let bytes = fs::read(path).map_err(file_error)?;
    Ok(Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect())
}

/// 名前から、いつ取ったものかを読む。前の版が付けた名前も読む
fn read_name(path: PathBuf) -> Option<Backup> {
    let name = path.file_name()?.to_str()?.strip_suffix(".db")?;
    let (made_at, auto) = name.strip_prefix("まるなげ会計 ").map_or_else(|| read_old_name(name), read_new_name)?;
    Some(Backup { made_at, auto, path })
}

fn digits(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit())
}

/// `2026-12-28 15時30分 自動`。同じ分に取ったものがあれば `2026-12-28 15時30分12秒 自動`
fn read_new_name(name: &str) -> Option<(String, bool)> {
    let (at, kind) = name.rsplit_once(' ')?;
    let auto = match kind {
        "自動" => true,
        "手動" => false,
        _ => return None,
    };
    let (day, time) = at.split_once(' ')?;
    let (hour, rest) = time.split_once('時')?;
    let (minute, second) = rest.split_once('分')?;
    let second = if second.is_empty() { None } else { Some(second.strip_suffix('秒')?) };
    let days: Vec<_> = day.split('-').collect();
    let is_day = matches!(days[..], [y, m, d] if digits(y, 4) && digits(m, 2) && digits(d, 2));
    if !is_day || !digits(hour, 2) || !digits(minute, 2) || !second.is_none_or(|s| digits(s, 2)) {
        return None;
    }
    let second = second.map_or(String::new(), |s| format!(":{s}"));
    Some((format!("{day} {hour}:{minute}{second}"), auto))
}

/// `marunage-20261228-153012`、`marunage-20261228-153012-auto`、`marunage-20261228-auto`
fn read_old_name(name: &str) -> Option<(String, bool)> {
    let name = name.strip_prefix("marunage-")?;
    let (name, auto) = name.strip_suffix("-auto").map_or((name, false), |name| (name, true));
    let (day, time) = name.split_once('-').map_or((name, None), |(day, time)| (day, Some(time)));
    if !digits(day, 8) || !time.map_or(auto, |time| digits(time, 6)) {
        return None;
    }
    let day = format!("{}-{}-{}", &day[..4], &day[4..6], &day[6..]);
    Some((time.map_or(day.clone(), |t| format!("{day} {}:{}:{}", &t[..2], &t[2..4], &t[4..])), auto))
}

/// 最後に取った、その日の自動のバックアップの控え。帳簿の隣に置く。
/// 帳簿の中に置くと、控えるだけで帳簿が変わってしまう
struct Note {
    /// 中身の照合値
    digest: String,
    /// 保存したファイル。新しい帳簿で、まだ保存するものがなければ空
    path: PathBuf,
}

impl SqliteLedger {
    /// いまの日時を、決まった形で
    fn clock(&self, form: &str, later: u32) -> Result<String> {
        let sql = "SELECT strftime(?, 'now', 'localtime', ? || ' seconds')";
        self.db.query_row(sql, (form, later), |r| r.get(0)).map_err(storage)
    }

    /// まだない名前。同じ分に取ったものがあれば秒まで付け、それもあれば1秒ずつずらす。
    /// どちらが新しいか分かるように、自動と手動の間でも時刻を重ねない
    fn new_path(&self, folder: &Path, auto: bool) -> Result<PathBuf> {
        let path = |at: &str, auto| folder.join(format!("{at} {}.db", if auto { "自動" } else { "手動" }));
        let taken = |at: &str| path(at, true).exists() || path(at, false).exists();
        let mut at = self.clock("まるなげ会計 %Y-%m-%d %H時%M分", 0)?;
        let mut later = 0;
        while taken(&at) {
            at = self.clock("まるなげ会計 %Y-%m-%d %H時%M分%S秒", later)?;
            later += 1;
        }
        Ok(path(&at, auto))
    }

    fn note(&self) -> Option<Note> {
        let text = fs::read_to_string(self.path.with_extension("saved")).ok()?;
        let (digest, path) = text.split_once('\n')?;
        Some(Note { digest: digest.into(), path: path.into() })
    }

    fn set_note(&self, digest: &str, path: &str) -> Result<()> {
        fs::write(self.path.with_extension("saved"), format!("{digest}\n{path}")).map_err(file_error)
    }

    /// 作ったばかりの帳簿は、何か変えるまで保存しない
    pub(super) fn note_fresh(&self) -> Result<()> {
        let part = self.path.with_extension("part");
        export(&self.db, &part)?;
        self.set_note(&digest(&part)?, "")?;
        fs::remove_file(&part).map_err(file_error)
    }

    /// 帳簿の形を変える前に、元のまま残す。保存先に書けなければ、帳簿の隣に残す
    pub(super) fn keep_old(&self, version: usize) -> Result<()> {
        let folder = self.backup_folder()?;
        if self.new_path(&folder, true).and_then(|path| save(&self.db, &path)).is_ok() {
            return Ok(());
        }
        let beside = self.path.with_extension(format!("v{version}.db"));
        if beside.exists() { Ok(()) } else { save(&self.db, &beside) }
    }

    /// 前に自分が取った、その日の自動のバックアップ。新しいものを取ったら消す
    fn older_today(&self, note: Option<Note>) -> Result<Option<PathBuf>> {
        let (folder, today) = (self.backup_folder()?, self.clock("%Y-%m-%d", 0)?);
        let mine = note.map(|n| n.path).filter(|p| p.parent() == Some(&folder) && p.exists());
        Ok(mine.filter(|p| read_name(p.clone()).is_some_and(|b| b.auto && b.made_at.starts_with(&today))))
    }

    /// ファイルが書かれた日時。`2026-12-28 15:30:12`
    fn written_at(&self, path: &Path) -> Option<String> {
        let time = fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        let sql = "SELECT datetime(?, 'unixepoch', 'localtime')";
        self.db.query_row(sql, [i64::try_from(time.as_secs()).ok()?], |r| r.get(0)).ok()
    }
}

/// バックアップを、メモリーの中で、この版の形にそろえて確かめる。元のファイルは変えない
fn load(file: &Path) -> Result<Connection> {
    let mut db = Connection::open_in_memory().map_err(storage)?;
    let bad = |_| Error::BadBackup;
    read(file).and_then(|from| copy(&from, &mut db)).map_err(bad)?;
    let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(bad)?;
    let ours = db.query_row("SELECT COUNT(*) FROM entry_revisions", [], |_| Ok(())).is_ok();
    if version == 0 || !ours || !is_sound(&db).map_err(bad)? {
        return Err(Error::BadBackup);
    }
    migrate(&mut db)?;
    Ok(db)
}

fn look(db: &Connection) -> rusqlite::Result<Glance> {
    let years = "SELECT MIN(CAST(substr(date, 1, 4) AS INTEGER)), MAX(CAST(substr(date, 1, 4) AS INTEGER))
                 FROM current_entries";
    let (first, last): (Option<u16>, Option<u16>) = db.query_row(years, [], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let entries = db.query_row("SELECT COUNT(*) FROM current_entries WHERE kind='normal'", [], |r| r.get(0))?;
    let newest = "SELECT date, summary FROM current_entries WHERE kind='normal' ORDER BY date DESC, entry_no DESC";
    let newest = db.query_row(&format!("{newest} LIMIT 1"), [], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
    Ok(Glance { years: first.zip(last), entries, last: newest })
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

    fn save_daily(&self) -> Result<bool> {
        // 変わっていなければ保存先に触らないように、帳簿の隣に書き出して比べる
        let here = self.path.with_extension("part");
        export(&self.db, &here)?;
        let (digest, note) = (digest(&here)?, self.note());
        let saved = |n: &Note| n.digest == digest && (n.path.as_os_str().is_empty() || n.path.exists());
        if note.as_ref().is_some_and(saved) {
            fs::remove_file(&here).map_err(file_error)?;
            return Ok(false);
        }
        let older = self.older_today(note)?;
        let path = self.new_path(&self.backup_folder()?, true)?;
        let part = path.with_extension("part");
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(file_error)?;
        }
        fs::copy(&here, &part).map_err(file_error)?;
        fs::remove_file(&here).map_err(file_error)?;
        finish(&part, &path)?;
        let text = path.to_str().ok_or_else(|| Error::Storage("保存先の名前が読めません".into()))?;
        self.set_note(&digest, text)?;
        // 消せなくても、新しいものは取れている
        if let Some(older) = older {
            let _ = fs::remove_file(older);
        }
        Ok(true)
    }

    fn save_backup(&self, auto: bool) -> Result<()> {
        save(&self.db, &self.new_path(&self.backup_folder()?, auto)?)
    }

    fn backups(&self) -> Result<Vec<Backup>> {
        let files = match fs::read_dir(self.backup_folder()?) {
            Ok(files) => files,
            // まだ一度も保存していない
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(file_error(e)),
        };
        let mut list: Vec<_> = files.filter_map(|f| self.backup_at(&f.ok()?.path())).collect();
        list.sort_by(|a, b| b.made_at.cmp(&a.made_at));
        Ok(list)
    }

    fn backup_at(&self, file: &Path) -> Option<Backup> {
        let mut backup = read_name(file.into())?;
        // 前の版の名前で時刻がないものは、書かれた時刻を出す。
        // 別の日なら、写したときなどに変わった時刻なので使わない
        if backup.made_at.len() == 10
            && let Some(at) = self.written_at(file).filter(|at| at.starts_with(&backup.made_at))
        {
            backup.made_at = at;
        }
        Some(backup)
    }

    fn delete_backup(&self, backup: &Backup) -> Result<()> {
        fs::remove_file(&backup.path).map_err(file_error)
    }

    fn glance(&self, file: Option<&Path>) -> Result<Glance> {
        match file {
            Some(file) => look(&load(file)?),
            None => look(&self.db),
        }
        .map_err(storage)
    }

    fn restore_backup(&mut self, file: &Path) -> Result<()> {
        copy(&load(file)?, &mut self.db).map_err(storage)
    }
}
