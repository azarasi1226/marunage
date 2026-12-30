//! バックアップ。会計の決まりではないので、domainには置かない。
use crate::Result;
use std::path::{Path, PathBuf};

mod auto_backup;
mod backup_folder;
mod backups;
mod restore_backup;
mod save_backup;
mod set_backup_folder;
pub(crate) use auto_backup::auto_backup;
pub(crate) use backup_folder::backup_folder;
pub(crate) use backups::backups;
pub(crate) use restore_backup::restore_backup;
pub(crate) use save_backup::save_backup;
pub(crate) use set_backup_folder::set_backup_folder;

/// 保存してあるバックアップ
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Backup {
    /// `2026-12-28 15:30:12`。自動のもので時刻が分からなければ、日付だけ
    pub made_at: String,
    /// ソフトを閉じるときに、自動で保存したか
    pub auto: bool,
    pub path: PathBuf,
}

pub trait BackupStore {
    /// 保存先のフォルダ
    fn backup_folder(&self) -> Result<PathBuf>;
    fn set_backup_folder(&mut self, folder: &Path) -> Result<()>;
    /// ソフトを開いてから、帳簿や設定を変えたか
    fn changed(&self) -> bool;
    /// 帳簿の全部を1つのファイルに保存する。自動のものは1日に1つで、同じ日なら新しいものに替える
    fn save_backup(&self, auto: bool) -> Result<()>;
    /// 保存先にあるものを、新しい順に返す
    fn backups(&self) -> Result<Vec<Backup>>;
    fn delete_backup(&self, backup: &Backup) -> Result<()>;
    /// 帳簿の全部を、ファイルの中身に替える。使えないファイルなら [`crate::Error::BadBackup`] で、何も変えない
    fn restore_backup(&mut self, file: &Path) -> Result<()>;
}
