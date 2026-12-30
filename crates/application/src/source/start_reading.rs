use super::{Terms, read_paper::PaperJob, read_table::TableJob};
use crate::{
    Account, AccountRepository, Ai, ClosingRepository, Date, HappenedQueryService, OpeningRepository, Paper, Result,
    Role, SourceRepository, opening::opening_entry,
};
use domain::{Source, check_open, find_account, role_id};
use std::{path::Path, sync::atomic::AtomicBool};

/// 開いたファイル
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub name: String,
    /// 中身の照合値
    pub digest: String,
    pub path: String,
    pub content: SourceContent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceContent {
    /// CSVやExcelの行
    Rows(Vec<Vec<String>>),
    /// 写真かPDF
    Paper(Paper),
}

/// このPCにある、明細と領収書のファイル
pub trait SourceFiles: Send + Sync {
    fn open(&self, path: &Path) -> Result<SourceFile>;
    /// 領収書を、いつものソフトで開いて見せる
    fn show(&self, path: &Path) -> Result<()>;
}

/// AIに読んでもらうところ。時間がかかるので、保存先とは切り離して動かせる
pub enum ReadJob {
    /// CSVやExcelなどの表。AIには列の意味だけを聞く
    Table(TableJob),
    /// 写真やPDF。AIに中身を読んでもらう
    Paper(Box<PaperJob>),
}

impl ReadJob {
    pub fn run(self, ai: &dyn Ai, stop: &AtomicBool) -> Result<Source> {
        match self {
            Self::Table(job) => job.run(ai, stop),
            Self::Paper(job) => job.run(ai, stop),
        }
    }
}

/// 取り込むのは `year` の行だけ。同じファイルを取り込んでいれば断る。まだ仕分けられる行があれば、もう一度仕分けられるようにして `None` を返す
pub fn start_reading<S>(store: &mut S, file: SourceFile, year: u16, today: Date) -> Result<Option<ReadJob>>
where
    S: SourceRepository + AccountRepository + HappenedQueryService + OpeningRepository + ClosingRepository + ?Sized,
{
    check_open(store.closed_through()?, year)?;
    if let Some(mut same) = store.same_source(&file.digest)? {
        same.reopen(year)?;
        store.save_source(&same)?;
        return Ok(None);
    }
    let accounts = store.accounts()?;
    let own = find_account(&accounts, role_id(&accounts, Role::OwnerLoan)?)?.clone();
    let first_year = opening_entry(store)?.map(|e| e.body.date().year());
    let SourceFile { name, digest, path, content } = file;
    Ok(Some(match content {
        SourceContent::Rows(rows) => {
            let wallets = accounts.into_iter().filter(Account::has_statement).collect();
            ReadJob::Table(TableJob { name, digest, rows, terms: Terms { own, wallets, first_year, year } })
        }
        SourceContent::Paper(paper) => {
            let find = |name: &str| accounts.iter().find(|a| a.shown && a.name == name).cloned();
            // 事業用の現金や口座を使ってきた人だけ、それにする
            let past = store.happened(today.year() - 1, today.year())?;
            let used = |name| find(name).filter(|a| past.iter().any(|h| h.credits.contains(&a.id)));
            let cash = used("現金").unwrap_or_else(|| own.clone());
            let bank = used("普通預金");
            let card = find("未払金").unwrap_or_else(|| own.clone());
            let wallets = accounts.into_iter().filter(Account::has_statement).collect();
            let terms = Terms { own, wallets, first_year, year };
            ReadJob::Paper(Box::new(PaperJob { name, digest, path, paper, today, card, cash, bank, terms }))
        }
    }))
}
