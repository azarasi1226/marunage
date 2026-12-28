use crate::{Account, Ledger, Result};
use domain::text::half_width;

impl Ledger {
    /// 名前か読みに `text` を含む科目。ふだん選ぶ科目を先に返す。
    /// 空なら、選ぶときに出す科目だけを返す
    pub fn find_accounts(&self, text: &str) -> Result<Vec<Account>> {
        let text = hiragana(&half_width(text));
        let mut hits = self.store.accounts()?;
        hits.retain(|a| !a.is_auto());
        hits.retain(|a| {
            if text.is_empty() { a.shown } else { hiragana(&a.name).contains(&text) || a.reading.contains(&text) }
        });
        hits.sort_by_key(|a| !a.shown);
        Ok(hits)
    }
}

/// カタカナで打っても読みで探せるようにする
fn hiragana(s: &str) -> String {
    let shift = |c| match c {
        'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        _ => c,
    };
    s.chars().map(shift).collect()
}
