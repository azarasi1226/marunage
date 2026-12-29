use crate::{AccountId, EntriesQueryService, EntryView, Result};
use domain::text::half_width;
use std::collections::BTreeSet;

/// 空白で区切った言葉をすべて含むものを探す。`-` で始まる言葉を含むものは除く
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    pub text: String,
    /// 1から12
    pub month: Option<u8>,
    pub account_id: Option<AccountId>,
}

/// 探した結果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// 日付の古い順
    pub entries: Vec<EntryView>,
    /// 月だけを外して探したときに、仕訳のある月。選べる月を並べるのに使う
    pub months: BTreeSet<u8>,
}

/// `2027-06-13` の形の日付の月
pub fn month_of(date: &str) -> Option<u8> {
    date.get(5..7)?.parse().ok()
}

impl Filter {
    fn hits(&self, e: &EntryView) -> bool {
        let account = self.account_id.is_none_or(|id| e.lines.iter().any(|l| l.account_id == Some(id)));
        account && {
            let text = plain(&self.text);
            text.split_whitespace().all(|word| match word.strip_prefix('-').filter(|w| !w.is_empty()) {
                Some(word) => !has(e, word),
                None => has(e, word),
            })
        }
    }
}

pub fn find_entries(query: &dyn EntriesQueryService, year: u16, filter: &Filter) -> Result<Found> {
    let mut entries = query.entries(year)?;
    entries.retain(|e| filter.hits(e));
    let months = entries.iter().filter_map(|e| month_of(&e.date)).collect();
    entries.retain(|e| filter.month.is_none_or(|m| month_of(&e.date) == Some(m)));
    Ok(Found { entries, months })
}

fn plain(s: &str) -> String {
    half_width(&s.replace('\u{3000}', " ")).to_lowercase()
}

fn has(e: &EntryView, word: &str) -> bool {
    // 数字だけなら、金額か番号がちょうど同じもの。摘要の中の数字も見る
    let digits = word.trim_end_matches('円').replace(',', "");
    if let Ok(n) = digits.parse::<i64>()
        && (e.no.get() == n || e.total() == n || e.lines.iter().any(|l| l.amount == n))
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
