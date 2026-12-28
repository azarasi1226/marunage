use super::{DATA, ask};
use crate::{Ai, Date, Error, Paper, Result};
use domain::{Account, Amount, Receipt, Source, find_account};
use serde::Deserialize;
use std::sync::atomic::AtomicBool;

const GUIDE: &str = r#"領収書やレシートを見せます。写っているものを1枚ずつ、JSONだけで答えてください。
{"receipts": [{"date": "2027-06-13", "total": 1080, "shop": "店の名前", "items": "買ったもの", "paid": "cash"}]}
- 何枚も写っていれば、全部を別々に答えます。領収書がなければ {"receipts": []} です。
- total は、実際に払った合計(税込み)。預かり金やお釣り、小計ではありません。
- date は西暦に直します。手書きの数字や薄い印字で、少しでも迷えば null にします。元号のない2桁の年は、令和か平成か西暦かがはっきりしなければ null にします。
- 読めないところや、はっきりしないところは推測せず null にします。
- items は、買ったものを短く。但し書きがあれば、その言葉。
- paid は、現金なら cash、クレジットカードなら card、電子マネーやQRなら emoney、書いていなければ null。"#;

/// 領収書を、AIに読んでもらうところ
pub struct ReceiptJob {
    pub(super) name: String,
    pub(super) digest: String,
    pub(super) path: String,
    pub(super) paper: Paper,
    pub(super) today: Date,
    pub(super) accounts: Vec<Account>,
    /// カードで払ったときと、それ以外のときに、払ったところとして選んでおく科目
    pub(super) card: i64,
    pub(super) cash: i64,
}

#[derive(Deserialize)]
struct Answer {
    receipts: Vec<Line>,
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
        let guide = format!("{GUIDE}\n- {}", DATA.replace("明細", "紙"));
        let answer: Answer = ask(ai, guide, "これを読んでください。".into(), Some(self.paper), stop)?;
        let by_card = answer.receipts.first().is_some_and(|r| r.paid.as_deref() == Some("card"));
        let receipts = answer.receipts.into_iter().map(|r| Receipt {
            date: r.date.and_then(|d| d.parse().ok()),
            total: r.total.and_then(|n| n.as_i64()).and_then(|n| Amount::new(n).ok()),
            text: [r.shop, r.items].into_iter().flatten().collect::<Vec<_>>().join(" "),
        });
        let mut source = Source::from_receipts(&self.name, &self.digest, &self.path, receipts.collect(), self.today)?;
        let wallet = if by_card { self.card } else { self.cash };
        source.choose_account(find_account(&self.accounts, wallet).map_err(|_| Error::NoWallet)?)?;
        Ok(source)
    }
}
