use crate::{AccountId, Action, EntryNo, Rev, Side};

/// 画面に出す仕訳の1行。科目の名前は、登録したときか今のもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineView {
    pub side: Side,
    /// まだ決まっていない下書きなら `None`
    pub account_id: Option<AccountId>,
    pub account_name: String,
    pub amount: i64,
}

/// 借方の合計
pub(crate) fn debit_total(lines: &[LineView]) -> i64 {
    lines.iter().filter(|l| l.side == Side::Debit).map(|l| l.amount).sum()
}

/// 画面に出す、仕訳の1つの版
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryView {
    pub no: EntryNo,
    pub rev: Rev,
    pub action: Action,
    pub date: String,
    pub summary: String,
    pub partner: String,
    pub recorded_at: String,
    pub lines: Vec<LineView>,
}

impl EntryView {
    /// 「水道光熱費 / 普通預金」の形
    pub fn accounts_label(&self) -> String {
        let names = |side| {
            let v: Vec<_> = self.lines.iter().filter(|l| l.side == side).map(|l| l.account_name.as_str()).collect();
            v.join("、")
        };
        if self.lines.is_empty() {
            return String::new();
        }
        format!("{} / {}", names(Side::Debit), names(Side::Credit))
    }
    pub fn total(&self) -> i64 {
        debit_total(&self.lines)
    }
}
