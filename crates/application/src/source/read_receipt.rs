use super::{DATA, ask, read_source::is_wallet};
use crate::{Ai, Date, Error, Paper, Result};
use domain::{Account, Amount, PaperRow, PaperStatement, Receipt, Source, SourceKind, find_account};
use serde::Deserialize;
use std::sync::atomic::AtomicBool;

const GUIDE: &str = r#"お金の紙を見せます。領収書やレシートか、口座やカードの明細かを見分けて、JSONだけで答えてください。

領収書、レシート、請求書なら、写っているものを1枚ずつ答えます。
{"receipts": [{"date": "2027-06-13", "total": 1080, "shop": "店の名前", "items": "買ったもの", "paid": "cash"}]}
- 何枚も写っていれば、全部を別々に答えます。領収書も明細もなければ {"receipts": []} です。
- total は、実際に払った合計(税込み)。預かり金やお釣り、小計ではありません。
- date は西暦に直します。手書きの数字や薄い印字で、少しでも迷えば null にします。元号のない2桁の年は、令和か平成か西暦かがはっきりしなければ null にします。
- 読めないところや、はっきりしないところは推測せず null にします。
- items は、買ったものを短く。但し書きがあれば、その言葉。
- paid は、現金なら cash、クレジットカードなら card、デビットカードなら debit、電子マネーやQRなら emoney。振込、商品券、いくつかの方法の組み合わせなど、どれにも当てはまらないか迷うときは other。払い方が書いていなければ null。

銀行の通帳や入出金の明細、カードの利用明細、電気やガスなどの何か月分もの料金の一覧なら、こう答えます。
{"statement": {"kind": "statement", "account": "科目", "total": null, "rows": [{"date": "2027-06-13", "out": 1080, "in": null, "balance": 95000, "text": "相手や内容"}]}}
- kind は、銀行やカードなら statement、料金の一覧なら bill です。
- rows は、お金の動きを上から順に、全部のページの分を1行も省かずに答えます。繰越や合計の行は入れません。
- out は出金かカードで使った金額(返金はマイナス)、in は入金、balance はその行のあとの残高。書いていなければ null です。
- date は西暦に直します。元号のない1〜2桁の年は、令和と西暦のうち、今日より前で今日に近いほうで読みます。年が書いていない行は、紙のほかの場所にある年や期間から分かるときだけ補います。
- 数字は紙のとおりに写します。読めなければ null にします。計算して補わないでください。
- total は、この紙の rows の出金の合計が印刷してあれば、その数字。繰越分や手数料などを含む請求額や、合計がないときは null です。
- account は、この明細の口座やカードに当たる科目。下の一覧の名前をそのまま使います。カードなら、多くは未払金です。料金の一覧や、迷うときは null にします。"#;

/// 領収書を、AIに読んでもらうところ
pub struct ReceiptJob {
    pub(super) name: String,
    pub(super) digest: String,
    pub(super) path: String,
    pub(super) paper: Paper,
    pub(super) today: Date,
    pub(super) accounts: Vec<Account>,
    /// 払い方ごとに、払ったところとして選んでおく科目
    pub(super) card: i64,
    pub(super) cash: i64,
    /// 事業の口座を帳簿で使っていなければ、どの口座か分からない
    pub(super) bank: Option<i64>,
    /// 料金の一覧と電子マネーで、払ったところとして選んでおく科目
    pub(super) own: i64,
    /// これより前の年は、もう仕訳を入れられない
    pub(super) first_year: Option<u16>,
    pub(super) year: u16,
    pub(super) through: Option<u16>,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    receipts: Vec<Line>,
    statement: Option<Book>,
}

#[derive(Deserialize)]
struct Book {
    kind: Option<String>,
    account: Option<String>,
    total: Option<serde_json::Number>,
    #[serde(default)]
    rows: Vec<BookLine>,
}

#[derive(Deserialize)]
struct BookLine {
    date: Option<String>,
    out: Option<serde_json::Number>,
    #[serde(rename = "in")]
    into: Option<serde_json::Number>,
    balance: Option<serde_json::Number>,
    text: Option<String>,
}

#[derive(Deserialize)]
struct Line {
    date: Option<String>,
    total: Option<serde_json::Number>,
    shop: Option<String>,
    items: Option<String>,
    paid: Option<String>,
}

impl ReceiptJob {
    pub fn run(self, ai: &dyn Ai, stop: &AtomicBool) -> Result<Source> {
        let names: Vec<_> = self.accounts.iter().filter(|a| is_wallet(a)).map(|a| a.name.as_str()).collect();
        let guide =
            format!("{GUIDE}\n\n{}\n今日: {}\n科目: {}", DATA.replace("明細", "紙"), self.today, names.join("、"));
        let answer: Answer = ask(ai, guide, "これを読んでください。".into(), Some(self.paper.clone()), stop)?;
        if let Some(book) = answer.statement {
            return self.statement(book);
        }
        let mut wallets = answer.receipts.iter().map(|r| self.wallet(r.paid.as_deref()));
        let first = wallets.next().flatten();
        let wallet = first.filter(|_| wallets.all(|w| w == first));
        let receipts = answer.receipts.into_iter().map(|r| Receipt {
            date: r.date.and_then(|d| d.parse().ok()),
            total: r.total.and_then(|n| n.as_i64()).and_then(|n| Amount::new(n).ok()),
            text: [r.shop, r.items].into_iter().flatten().collect::<Vec<_>>().join(" "),
        });
        let mut source = Source::from_receipts(&self.name, &self.digest, &self.path, receipts.collect(), self.today)?;
        source.choose_year(self.year, self.through)?;
        if let Some(wallet) = wallet {
            source.choose_account(find_account(&self.accounts, wallet).map_err(|_| Error::NoWallet)?)?;
        }
        Ok(source)
    }

    /// 払ったところ。決められない払い方は `None` にして、本人に選んでもらう
    fn wallet(&self, paid: Option<&str>) -> Option<i64> {
        match paid {
            Some("cash") | None => Some(self.cash),
            Some("card") => Some(self.card),
            Some("debit") => self.bank,
            Some("emoney") => Some(self.own),
            Some(_) => None,
        }
    }

    fn statement(self, book: Book) -> Result<Source> {
        let yen = |n: Option<serde_json::Number>| n.and_then(|n| n.as_i64());
        let kind = if book.kind.as_deref() == Some("bill") { SourceKind::Bill } else { SourceKind::Csv };
        let row = |r: BookLine| PaperRow {
            date: r.date.and_then(|d| d.parse().ok()),
            out: yen(r.out),
            into: yen(r.into),
            balance: yen(r.balance),
            text: r.text.unwrap_or_default(),
        };
        let read = PaperStatement { rows: book.rows.into_iter().map(row).collect(), total: yen(book.total) };
        let mut source = Source::from_statement(kind, &self.name, &self.digest, &read, self.today)?;
        if let Some(year) = self.first_year {
            source.drop_before(year)?;
        }
        source.choose_year(self.year, self.through)?;
        if kind == SourceKind::Bill {
            source.choose_account(find_account(&self.accounts, self.own)?)?;
        }
        let named = |a: &&Account| is_wallet(a) && book.account.as_deref() == Some(a.name.as_str());
        if let Some(account) = self.accounts.iter().find(named) {
            source.choose_account(account)?;
        }
        Ok(source)
    }
}
