use crate::{Draft, EntryView, LineView};
use domain::text::without_dates;

/// 画面に出す、承認待ちの下書き
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftView {
    pub draft: Draft,
    /// どの年の分か。日付が決まっていなければ、取り込んだ年か、頼んだ年
    pub year: u16,
    /// 変更前の仕訳。追加なら `None`
    pub before: Option<EntryView>,
    /// 二重かもしれない、帳簿にある仕訳
    pub twin: Option<EntryView>,
    /// もとの領収書の画像の場所
    pub paper: Option<String>,
    /// 承認したあとの行。科目の名前は、今のもの。削除なら、消す仕訳の行
    pub lines: Vec<LineView>,
}

impl DraftView {
    /// 「電気代 6月分」なら「電気代」。同じものを並べるときに使う
    pub fn name(&self) -> String {
        let summary = match (&self.draft.body, &self.before) {
            (Some(body), _) => &body.summary,
            (None, Some(before)) => &before.summary,
            _ => return String::new(),
        };
        let name = without_dates(summary);
        if name.is_empty() { summary.clone() } else { name }
    }

    /// `2027-06-13` の形。決まっていなければ空
    pub fn date(&self) -> String {
        match (&self.draft.body, &self.before) {
            (Some(body), _) => body.date.map(|d| d.to_string()).unwrap_or_default(),
            (None, Some(before)) => before.date.clone(),
            _ => String::new(),
        }
    }

    /// 借方の合計。決まっていなければ0
    pub fn total(&self) -> i64 {
        self.lines.iter().filter(|l| l.side == crate::Side::Debit).map(|l| l.amount).sum()
    }
}

/// 1回の依頼で作られた下書きのまとまり
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftSet {
    pub id: i64,
    pub title: String,
    pub created_by: String,
    pub created_at: String,
    pub drafts: Vec<DraftView>,
}

impl DraftSet {
    /// その年の下書きだけにする。1件もなければ `None`
    pub fn of_year(mut self, year: u16) -> Option<Self> {
        self.drafts.retain(|d| d.year == year);
        Some(self).filter(|s| !s.drafts.is_empty())
    }
}
