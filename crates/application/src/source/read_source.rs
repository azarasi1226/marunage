use super::{DATA, ask};
use crate::{Account, AccountRepository, Ai, Error, Kind, Result, SourceRepository};
use domain::{Layout, MoneyColumns, Source};
use serde::Deserialize;
use std::{fmt::Write, path::Path, sync::atomic::AtomicBool};

/// 開いた明細のファイル
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub name: String,
    /// 中身の照合値
    pub digest: String,
    pub rows: Vec<Vec<String>>,
}

/// このPCにある明細のファイル
pub trait SourceFiles: Send + Sync {
    fn open(&self, path: &Path) -> Result<SourceFile>;
}

const GUIDE: &str = r#"銀行かカードの明細のCSVの、はじめの部分を見せます。どの列に何があるかを、JSONだけで答えてください。
{"date": [列], "text": [列], "money": {...}, "account": "科目"}
- 列は、[ ]の中の番号です。
- date は、取引や利用の日。年、月、日が別の列なら、その順に3つ。
- text は、相手や内容が分かる列。残高や番号の列は入れません。
- money は、次のどれか1つ。残高の列を選ばないでください。
  - 出金と入金が別の列: {"kind": "split", "out": 列, "in": 列}
  - 1つの列で、出金がマイナス: {"kind": "signed", "column": 列}
  - 1つの列で、使った金額(カードの利用明細など): {"kind": "spent", "column": 列}
  - 金額が1つの列で、出金か入金かが別の列に言葉で書いてある: {"kind": "marked", "column": 列, "mark": 列, "out": ["出金を表す言葉"], "in": ["入金を表す言葉"]}
- account は、この明細の口座やカードに当たる科目。下の一覧の名前をそのまま使います。カードなら、多くは未払金です。迷うときは null にします。
- 銀行やカードの明細でなければ {} と答えてください。"#;

/// AIに見せる行と、1つのマスの長さ
const ROWS: usize = 20;
const CELL: usize = 40;

/// 列の意味を、AIに聞くところ。時間がかかるので、保存先とは切り離して動かせる
pub struct ReadJob {
    file: SourceFile,
    wallets: Vec<Account>,
}

/// 同じファイルを取り込んでいれば断る。前の下書きを全部却下していれば、もう一度仕分けられるようにして `None` を返す
pub fn start_reading(
    store: &mut (impl SourceRepository + AccountRepository + ?Sized),
    file: SourceFile,
) -> Result<Option<ReadJob>> {
    if let Some(mut same) = store.same_source(&file.digest)? {
        same.reopen()?;
        store.save_source(&same)?;
        return Ok(None);
    }
    let mut wallets = store.accounts()?;
    wallets.retain(|a| a.shown && a.role.is_none() && matches!(a.kind, Kind::Asset | Kind::Liability));
    Ok(Some(ReadJob { file, wallets }))
}

pub fn save_read(sources: &mut dyn SourceRepository, source: &Source) -> Result<i64> {
    sources.save_source(source)
}

#[derive(Deserialize)]
struct Answer {
    date: Option<Vec<usize>>,
    #[serde(default)]
    text: Vec<usize>,
    money: Option<Money>,
    account: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Money {
    Split {
        out: usize,
        #[serde(rename = "in")]
        into: usize,
    },
    Signed {
        column: usize,
    },
    Spent {
        column: usize,
    },
    Marked {
        column: usize,
        mark: usize,
        out: Vec<String>,
        #[serde(rename = "in")]
        into: Vec<String>,
    },
}

impl ReadJob {
    pub fn run(self, ai: &dyn Ai, stop: &AtomicBool) -> Result<Source> {
        let names: Vec<_> = self.wallets.iter().map(|a| a.name.as_str()).collect();
        let guide = format!("{GUIDE}\n- {DATA}\n\n科目: {}", names.join("、"));
        let answer: Answer = ask(ai, guide, self.sample(), stop)?;
        let date = answer.date.filter(|d| !d.is_empty()).ok_or(Error::NotStatement)?;
        let money = match answer.money.ok_or(Error::NotStatement)? {
            Money::Split { out, into } => MoneyColumns::Split { out, into },
            Money::Signed { column } => MoneyColumns::Signed(column),
            Money::Spent { column } => MoneyColumns::Spent(column),
            Money::Marked { column, mark, out, into } => MoneyColumns::Marked { amount: column, mark, out, into },
        };
        let layout = Layout { date, text: answer.text, money };
        let mut source = Source::new(&self.file.name, &self.file.digest, &layout, &self.file.rows)?;
        if let Some(account) = self.wallets.iter().find(|a| answer.account.as_deref() == Some(a.name.as_str())) {
            source.choose_account(account)?;
        }
        Ok(source)
    }

    fn sample(&self) -> String {
        let mut text = format!("ファイル名: {}\n", self.file.name);
        for row in self.file.rows.iter().take(ROWS) {
            for (i, cell) in row.iter().enumerate() {
                let cell: String = cell.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(CELL).collect();
                let _ = write!(text, "[{i}]{cell} ");
            }
            text.push('\n');
        }
        text
    }
}
