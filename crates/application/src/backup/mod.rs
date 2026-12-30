//! バックアップ。会計の決まりではないので、domainには置かない。
use crate::Result;
use std::path::{Path, PathBuf};

mod auto_backup;
mod backup_folder;
mod backups;
mod glance;
mod restore_backup;
mod save_backup;
mod set_backup_folder;
pub(crate) use auto_backup::auto_backup;
pub(crate) use backup_folder::backup_folder;
pub(crate) use backups::backups;
pub(crate) use glance::glance;
pub(crate) use restore_backup::restore_backup;
pub(crate) use save_backup::save_backup;
pub(crate) use set_backup_folder::set_backup_folder;

/// 保存してあるバックアップ
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Backup {
    /// `2026-12-28 15:30:12`。自動のもので時刻が分からなければ、日付だけ
    pub made_at: String,
    /// 自動で保存したか
    pub auto: bool,
    pub path: PathBuf,
}

/// 帳簿の中身のあらまし。戻す前に、いまの帳簿と見比べる
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Glance {
    /// 最初の年と、最後の年
    pub years: Option<(u16, u16)>,
    /// 仕訳の数。開始残高は数えない
    pub entries: u32,
    /// 日付が最後の仕訳の、日付と摘要
    pub last: Option<(String, String)>,
}

pub trait BackupStore {
    /// 保存先のフォルダ
    fn backup_folder(&self) -> Result<PathBuf>;
    fn set_backup_folder(&mut self, folder: &Path) -> Result<()>;
    /// その日の自動のバックアップを、いまの帳簿に替える。前に保存したときから変わっていなければ、何もせず `false`。
    /// ほかの帳簿が作ったものには上書きしない
    fn save_daily(&self) -> Result<bool>;
    /// 帳簿の全部を、新しいファイルに保存する
    fn save_backup(&self, auto: bool) -> Result<()>;
    /// 保存先にあるものを、新しい順に返す
    fn backups(&self) -> Result<Vec<Backup>>;
    /// ファイルの名前から、いつのバックアップかを読む。名前を変えてあれば `None`
    fn backup_at(&self, file: &Path) -> Option<Backup>;
    fn delete_backup(&self, backup: &Backup) -> Result<()>;
    /// 帳簿の中身のあらまし。`file` がなければ、いまの帳簿。使えないファイルなら [`crate::Error::BadBackup`]
    fn glance(&self, file: Option<&Path>) -> Result<Glance>;
    /// 帳簿の全部を、ファイルの中身に替える。使えないファイルなら [`crate::Error::BadBackup`] で、何も変えない
    fn restore_backup(&mut self, file: &Path) -> Result<()>;
}
