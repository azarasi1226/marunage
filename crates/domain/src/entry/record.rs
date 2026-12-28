use super::{Action, Side};
use crate::{Date, Result};

/// 帳簿に入っている仕訳の1行。科目の名前は、登録したときか今のもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryLine {
    pub side: Side,
    pub account_id: i64,
    pub account_name: String,
    pub amount: i64,
}

/// 仕訳の1つの版
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub no: i64,
    pub rev: i64,
    pub action: Action,
    pub date: String,
    pub summary: String,
    pub partner: String,
    pub recorded_at: String,
    pub lines: Vec<EntryLine>,
}

impl Entry {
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
        self.lines.iter().filter(|l| l.side == Side::Debit).map(|l| l.amount).sum()
    }
    pub fn year(&self) -> Result<u16> {
        Ok(self.date.parse::<Date>()?.year())
    }
}
