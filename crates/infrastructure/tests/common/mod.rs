//! テストで使う帳簿の置き場所
#![allow(dead_code)]
use application::Ledger;
use infrastructure::SqliteLedger;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// 終わったら消す、そのテストだけのフォルダ
pub struct Folder(PathBuf);

impl Folder {
    pub fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("marunage-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// このフォルダの `ledger.db`
    pub fn store(&self) -> SqliteLedger {
        SqliteLedger::open(&self.0.join("ledger.db")).unwrap()
    }

    pub fn ledger(&self) -> Ledger {
        Ledger::new(Box::new(self.store()))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// 保存しない、新しい帳簿
pub fn new_ledger() -> Ledger {
    Ledger::new(Box::new(SqliteLedger::in_memory().unwrap()))
}
