use super::Sorting;
use crate::{AccountId, Amount, Date, DraftBody, DraftLine, NewDraft, Side, text::plain};

/// 原文を残す長さ
pub(super) const TEXT: usize = 300;

/// 明細の1行か、領収書の1枚
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceItem {
    /// まだ保存していなければ0
    pub id: i64,
    /// ファイルの中で何行目か
    pub row: i64,
    /// 領収書では、読めないことがある
    pub date: Option<Date>,
    pub amount: Option<Amount>,
    /// 出ていったお金か
    pub out: bool,
    /// 明細の原文。長ければ途中まで
    pub text: String,
    /// もう下書きにしたか。下書きを全部却下したファイルでは、もう一度仕分けられるので `false`
    pub done: bool,
}

impl SourceItem {
    /// 追加の下書きにする。`wallet` は、お金の出入りした科目
    pub(super) fn draft(&self, sorting: &Sorting, wallet: AccountId) -> NewDraft {
        // 口座と同じ科目では仕訳にならないので、本人に選んでもらう
        let (wallet, other) = (Some(wallet), sorting.account_id.filter(|id| *id != wallet));
        let (debit, credit) = if self.out { (other, wallet) } else { (wallet, other) };
        let line = |side, account_id| DraftLine { side, account_id, amount: self.amount };
        let body = DraftBody {
            date: self.date,
            summary: sorting.summary.clone(),
            partner: sorting.partner.clone(),
            lines: vec![line(Side::Debit, debit), line(Side::Credit, credit)],
        };
        NewDraft::create(body, sorting.reason.clone()).of_item(self.id)
    }

    /// 同じ相手かを見分ける。店の番号や日付が変わっても同じにする
    pub fn key(&self) -> String {
        source_key(&self.text)
    }

    /// その年の行か。日付が読めていなければ、取り込む年の分とする
    pub(super) fn is_in(&self, year: u16) -> bool {
        self.date.is_none_or(|d| d.year() == year)
    }
}

/// 明細の原文から、数字や記号を除く
pub fn source_key(text: &str) -> String {
    let key = plain(text);
    if key.is_empty() { text.trim().into() } else { key }
}
