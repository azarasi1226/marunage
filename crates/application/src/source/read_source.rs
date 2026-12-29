use super::{DATA, ask, read_receipt::ReceiptJob};
use crate::{
    Account, AccountRepository, Ai, ClosingRepository, Date, Error, HappenedQueryService, Kind, OpeningRepository,
    Paper, Result, Role, SourceKind, SourceRepository,
};
use domain::{Layout, MoneyColumns, Source, check_open, find_account, role_id};
use serde::Deserialize;
use std::{fmt::Write, path::Path, sync::atomic::AtomicBool};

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
    /// 明細の行
    Rows(Vec<Vec<String>>),
    /// 領収書
    Paper(Paper),
}

/// このPCにある、明細と領収書のファイル
pub trait SourceFiles: Send + Sync {
    fn open(&self, path: &Path) -> Result<SourceFile>;
    /// 領収書を、いつものソフトで開いて見せる
    fn show(&self, path: &Path) -> Result<()>;
}

const GUIDE: &str = r#"お金の動きが載っているファイルの、一部の行を見せます。どの列に何があるかを、JSONだけで答えてください。
{"kind": "statement", "tables": [{"from": 行, "to": 行, "label": null, "date": [列], "text": [列], "money": {...}}], "account": "科目"}
- kind は、銀行やカードの明細なら statement、電気、ガス、水道、電話などの会社が出した料金の一覧なら bill です。
- tables は、支払いや入金の載っている表です。ふつうは1つ。違う表が縦に並んでいるときや、Excelのシートが分かれているときは、表ごとに分けます。同じ動きをまとめ直しただけの集計の表は入れません。使用量だけの表のように、お金の載っていない表は入れません。
- from と to は、その表の最初と最後の行の番号。途中の行は「(N行省略)」として見せていないことがあります。省略のあとまで続く表なら、to は省略のあとの最後の行にします。最後の行が分からなければ、to は null にします。
- label は、表の全部が同じものの料金のときの、摘要になる短い言葉(例: 電気代)。銀行やカードの明細なら null です。
- 列は、[ ]の中の番号です。
- date は、取引や利用の日。年、月、日が別の列なら、その順に3つ。料金の一覧なら、請求か支払いの日です。
- text は、相手や内容が分かる列。残高や番号の列は入れません。料金の一覧なら、何月分か分かる使用期間などの列です。
- money は、次のどれか1つ。残高や使用量の列を選ばないでください。
  - 出金と入金が別の列: {"kind": "split", "out": 列, "in": 列}
  - 1つの列で、出金がマイナス: {"kind": "signed", "column": 列}
  - 1つの列で、使った金額(カードの利用明細や、料金の一覧など): {"kind": "spent", "column": 列}
  - 金額が1つの列で、出金か入金かが別の列に言葉で書いてある: {"kind": "marked", "column": 列, "mark": 列, "out": ["出金を表す言葉"], "in": ["入金を表す言葉"]}
- account は、この明細の口座やカードに当たる科目。下の一覧の名前をそのまま使います。カードなら、多くは未払金です。料金の一覧や、迷うときは null にします。
- お金の動きが載っていなければ {"tables": []} と答えてください。"#;

/// AIに見せる行。はじめと、表が変わったところ
const ROWS: usize = 20;
const AROUND: usize = 4;
const MOST: usize = 600;
/// 1つのマスの長さ
const CELL: usize = 40;

/// AIに読んでもらうところ。時間がかかるので、保存先とは切り離して動かせる
pub enum ReadJob {
    Csv(CsvJob),
    Receipt(ReceiptJob),
}

/// 列の意味を、AIに聞くところ
pub struct CsvJob {
    name: String,
    digest: String,
    rows: Vec<Vec<String>>,
    wallets: Vec<Account>,
    /// 料金の一覧で、払ったところとして選んでおく科目
    own: Account,
    /// 使い始めの年。これより前の行は除く
    first_year: Option<u16>,
    year: u16,
    through: Option<u16>,
}

/// 取り込むのは `year` の行だけ。同じファイルを取り込んでいれば断る。まだ仕分けられる行があれば、もう一度仕分けられるようにして `None` を返す
pub fn start_reading<S>(store: &mut S, file: SourceFile, year: u16, today: Date) -> Result<Option<ReadJob>>
where
    S: SourceRepository + AccountRepository + HappenedQueryService + OpeningRepository + ClosingRepository + ?Sized,
{
    let through = store.closed_through()?;
    check_open(through, year)?;
    if let Some(mut same) = store.same_source(&file.digest)? {
        same.reopen(year, through)?;
        store.save_source(&same)?;
        return Ok(None);
    }
    let SourceFile { name, digest, path, content } = file;
    let mut accounts = store.accounts()?;
    let first_year = store.opening()?.filter(|e| !e.deleted).map(|e| e.body.date().year());
    Ok(Some(match content {
        SourceContent::Rows(rows) => {
            let own = find_account(&accounts, role_id(&accounts, Role::OwnerLoan)?)?.clone();
            accounts.retain(is_wallet);
            ReadJob::Csv(CsvJob { name, digest, rows, wallets: accounts, own, first_year, year, through })
        }
        SourceContent::Paper(paper) => {
            let own = role_id(&accounts, Role::OwnerLoan)?;
            let find = |name: &str| accounts.iter().find(|a| a.shown && a.name == name).map(|a| a.id);
            // 事業用の現金や口座を使ってきた人だけ、それにする
            let past = store.happened(today.year() - 1, today.year())?;
            let used = |name| find(name).filter(|id| past.iter().any(|h| h.credits.contains(id)));
            let cash = used("現金").unwrap_or(own);
            let bank = used("普通預金");
            let card = find("未払金").unwrap_or(own);
            ReadJob::Receipt(ReceiptJob {
                name,
                digest,
                path,
                paper,
                today,
                card,
                cash,
                bank,
                own,
                first_year,
                year,
                through,
                accounts,
            })
        }
    }))
}

/// 明細の口座やカードとして、AIに選ばせる科目
pub(super) fn is_wallet(a: &Account) -> bool {
    a.shown && a.role.is_none() && matches!(a.kind, Kind::Asset | Kind::Liability)
}

impl ReadJob {
    pub fn run(self, ai: &dyn Ai, stop: &AtomicBool) -> Result<Source> {
        match self {
            Self::Csv(job) => job.run(ai, stop),
            Self::Receipt(job) => job.run(ai, stop),
        }
    }
}

pub fn save_read(sources: &mut dyn SourceRepository, source: &Source) -> Result<i64> {
    // 同時に読んでいるあいだに、同じファイルが先に入っていることがある
    if source.id == 0 && sources.same_source(&source.digest)?.is_some() {
        return Err(Error::SameFile);
    }
    sources.save_source(source)
}

#[derive(Deserialize)]
struct Answer {
    kind: Option<String>,
    #[serde(default)]
    tables: Vec<Table>,
    account: Option<String>,
}

#[derive(Deserialize)]
struct Table {
    from: Option<usize>,
    to: Option<usize>,
    label: Option<String>,
    date: Vec<usize>,
    #[serde(default)]
    text: Vec<usize>,
    money: Money,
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

impl CsvJob {
    fn run(self, ai: &dyn Ai, stop: &AtomicBool) -> Result<Source> {
        let names: Vec<_> = self.wallets.iter().map(|a| a.name.as_str()).collect();
        let guide = format!("{GUIDE}\n- {DATA}\n\n科目: {}", names.join("、"));
        let answer: Answer = ask(ai, guide, self.sample(), None, stop)?;
        let kind = if answer.kind.as_deref() == Some("bill") { SourceKind::Bill } else { SourceKind::Csv };
        let tables: Vec<_> = answer.tables.into_iter().map(|t| t.layout(self.rows.len())).collect();
        let mut source = Source::from_tables(kind, &self.name, &self.digest, &tables, &self.rows)?;
        if let Some(year) = self.first_year {
            source.drop_before(year)?;
        }
        source.choose_year(self.year, self.through)?;
        if kind == SourceKind::Bill {
            source.choose_account(&self.own)?;
        }
        if let Some(account) = self.wallets.iter().find(|a| answer.account.as_deref() == Some(a.name.as_str())) {
            source.choose_account(account)?;
        }
        Ok(source)
    }

    /// 表が変わると列の数も変わるので、その前後も見せる
    fn sample(&self) -> String {
        let width = |i: usize| self.rows.get(i).map(Vec::len);
        let turns: Vec<_> = (1..self.rows.len()).filter(|i| width(*i) != width(i - 1)).collect();
        let near = |i: &usize| {
            *i < ROWS || i + 1 == self.rows.len() || turns.iter().any(|t| (t.saturating_sub(1)..t + AROUND).contains(i))
        };
        let mut text = format!("ファイル名: {}\n全部で{}行\n", self.name, self.rows.len());
        let mut next = 0;
        let mut skip = |text: &mut String, i: usize| {
            if i > next {
                let _ = writeln!(text, "({}行省略)", i - next);
            }
            next = i + 1;
        };
        for i in (0..self.rows.len()).filter(near).take(MOST) {
            skip(&mut text, i);
            let _ = write!(text, "{}行目: ", i + 1);
            for (n, cell) in self.rows[i].iter().enumerate() {
                let cell: String = cell.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(CELL).collect();
                let _ = write!(text, "[{n}]{cell} ");
            }
            text.push('\n');
        }
        skip(&mut text, self.rows.len());
        text
    }
}

impl Table {
    fn layout(self, last: usize) -> Layout {
        let money = match self.money {
            Money::Split { out, into } => MoneyColumns::Split { out, into },
            Money::Signed { column } => MoneyColumns::Signed(column),
            Money::Spent { column } => MoneyColumns::Spent(column),
            Money::Marked { column, mark, out, into } => MoneyColumns::Marked { amount: column, mark, out, into },
        };
        Layout {
            rows: (self.from.unwrap_or(1), self.to.unwrap_or(last)),
            label: self.label.unwrap_or_default(),
            date: self.date,
            text: self.text,
            money,
        }
    }
}
