use crate::{EntryView, Ledger, Result};
use domain::text::half_width;

/// 空白で区切った言葉をすべて含むものを探す。`-` で始まる言葉を含むものは除く
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    pub text: String,
    /// 1から12
    pub month: Option<u8>,
    pub account_id: Option<i64>,
}

impl Filter {
    fn hits(&self, e: &EntryView) -> bool {
        let month = self.month.is_none_or(|m| e.date.get(5..7) == Some(format!("{m:02}").as_str()));
        let account = self.account_id.is_none_or(|id| e.lines.iter().any(|l| l.account_id == id));
        month && account && {
            let text = plain(&self.text);
            text.split_whitespace().all(|word| match word.strip_prefix('-').filter(|w| !w.is_empty()) {
                Some(word) => !has(e, word),
                None => has(e, word),
            })
        }
    }
}

impl Ledger {
    /// 日付の古い順に返す
    pub fn find_entries(&self, year: u16, filter: &Filter) -> Result<Vec<EntryView>> {
        let mut entries = self.store.entries(year)?;
        entries.retain(|e| filter.hits(e));
        Ok(entries)
    }
}

fn plain(s: &str) -> String {
    half_width(&s.replace('\u{3000}', " ")).to_lowercase()
}

fn has(e: &EntryView, word: &str) -> bool {
    // 数字だけなら、金額か番号がちょうど同じもの。摘要の中の数字も見る
    let digits = word.trim_end_matches('円').replace(',', "");
    if let Ok(n) = digits.parse::<i64>()
        && (e.no == n || e.total() == n || e.lines.iter().any(|l| l.amount == n))
    {
        return true;
    }
    // 6/13 の形でも探せるようにする
    let day = e.date.get(5..).map(|d| d.trim_start_matches('0').replace("-0", "/").replace('-', "/"));
    day.as_deref() == Some(word)
        || e.date == word
        || [&e.summary, &e.partner]
            .into_iter()
            .chain(e.lines.iter().map(|l| &l.account_name))
            .any(|s| plain(s).contains(word))
}
