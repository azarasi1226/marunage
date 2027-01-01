//! AIから受け取る形。
use application::{Account, AccountId, DraftInput, EntryInput, EntryNo, LineInput, Proposal, Rev, Side, find_named};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
pub struct Year {
    /// 会計年度(1月から12月)。例: 2027
    pub year: u16,
}

#[derive(Deserialize, JsonSchema)]
pub struct Of {
    /// 仕訳の番号
    pub no: i64,
}

#[derive(Deserialize, JsonSchema)]
pub struct Search {
    /// 会計年度(1月から12月)。例: 2027
    pub year: u16,
    /// 摘要、取引先、科目、金額、日付から探す言葉。空白で区切るとすべてを含むもの
    pub text: Option<String>,
    /// 1から12
    pub month: Option<u8>,
    /// 勘定科目の名前
    pub account: Option<String>,
}

/// 借方か貸方の1行
#[derive(Deserialize, JsonSchema)]
pub struct Leg {
    /// 勘定科目の名前。何に使ったか分からなければ省く。何で払ったか(受け取ったか)は省けないので、分からなければユーザーに聞く
    pub account: Option<String>,
    /// 円。分からなければ省く
    pub amount: Option<i64>,
}

/// 仕訳の内容。借方と貸方の合計は同じにする
#[derive(Deserialize, JsonSchema)]
pub struct Body {
    /// 2027-06-13 の形。分からなければ省く
    pub date: Option<String>,
    /// 何のお金か。過去の同じ支払いとそろえる。例: 電気代
    pub summary: String,
    /// 取引先。払ったか受け取った相手の名前。過去の同じ相手とそろえる。分からなければ省く。例: 東京ガス
    pub partner: Option<String>,
    pub debits: Vec<Leg>,
    pub credits: Vec<Leg>,
}

// 案の種類。`///` で書くとAIに渡すツールの形が変わるので、ここだけ `//` にする
#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    // 仕訳を足す
    Create,
    // 仕訳を直す
    Update,
    // 仕訳を消す
    Delete,
}

#[derive(Deserialize, JsonSchema)]
pub struct Change {
    pub kind: Kind,
    /// 直すか消す仕訳の番号。create では省く
    pub no: Option<i64>,
    /// 直すか消す仕訳の、見ていた版(search_entries の rev)。create では省く
    pub rev: Option<i64>,
    /// 変更後の内容の全部。delete では省く
    pub entry: Option<Body>,
    /// そう考えた理由を短く。ユーザーが承認するときに読む。例: 去年も同じ科目
    pub reason: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct ChangeSet {
    /// 会計年度(1月から12月)。例: 2027
    pub year: u16,
    /// 依頼の短い題名。例: ガス代 1〜12月
    pub title: String,
    pub changes: Vec<Change>,
}

#[derive(Deserialize, JsonSchema)]
pub struct DraftFix {
    /// list_drafts の id
    pub id: i64,
    /// 会計年度(1月から12月)。例: 2027
    pub year: u16,
    #[serde(rename = "entry")]
    pub body: Body,
}

pub fn account_id(accounts: &[Account], name: &str) -> Result<AccountId, String> {
    let found = find_named(accounts, name).map(|a| a.id);
    found.ok_or_else(|| format!("「{name}」という科目はありません。list_accounts の名前を使ってください"))
}

impl Body {
    pub fn read(&self, accounts: &[Account]) -> Result<EntryInput, String> {
        let line = |side| {
            move |l: &Leg| {
                let account_id = l.account.as_ref().map(|name| account_id(accounts, name)).transpose()?;
                Ok(LineInput { side, account_id, amount: l.amount.map(|n| n.to_string()).unwrap_or_default() })
            }
        };
        if self.debits.is_empty() || self.credits.is_empty() {
            return Err(
                "debits と credits の両方に、1行以上が要ります。何に使ったか分からない行は account を省いてください。何で払ったか分からなければ、ユーザーに聞いてください".into()
            );
        }
        let debits = self.debits.iter().map(line(Side::Debit));
        Ok(EntryInput {
            date: self.date.clone().unwrap_or_default(),
            summary: self.summary.clone(),
            partner: self.partner.clone().unwrap_or_default(),
            lines: debits.chain(self.credits.iter().map(line(Side::Credit))).collect::<Result<_, String>>()?,
        })
    }
}

impl Change {
    pub fn read(&self, accounts: &[Account]) -> Result<DraftInput, String> {
        let target = || {
            let no = self.no.and_then(EntryNo::new);
            no.zip(self.rev.and_then(Rev::new)).ok_or("no と rev が要ります")
        };
        let entry = || self.entry.as_ref().ok_or("entry が要ります")?.read(accounts);
        let proposal = match self.kind {
            Kind::Create => Proposal::Create(entry()?),
            Kind::Update => {
                let (no, rev) = target()?;
                Proposal::Update { no, rev, after: entry()? }
            }
            Kind::Delete => {
                let (no, rev) = target()?;
                Proposal::Delete { no, rev }
            }
        };
        Ok(DraftInput { proposal, reason: self.reason.clone() })
    }
}
