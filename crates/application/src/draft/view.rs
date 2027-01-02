use crate::{Draft, EntryView, LineView, Side};
use domain::text::name_of;

/// 画面に出す、承認待ちの下書き
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftView {
    pub draft: Draft,
    /// どの年の分か。日付が決まっていなければ、取り込んだ年か、頼んだ年
    pub year: u16,
    /// 変更前の仕訳。追加なら `None`
    pub before: Option<EntryView>,
    /// もう登録済みかもしれない、帳簿にある仕訳。日付の順
    pub twins: Vec<EntryView>,
    /// もとの領収書の画像の場所
    pub paper: Option<String>,
    /// 承認したあとの行。科目の名前は、今のもの。削除なら、消す仕訳の行
    pub lines: Vec<LineView>,
}

impl DraftView {
    /// 「電気代 6月分」なら「電気代」。同じものを並べるときに使う
    pub fn name(&self) -> String {
        match (&self.draft.body, &self.before) {
            (Some(body), _) => name_of(body.summary()),
            (None, Some(before)) => name_of(&before.summary),
            _ => String::new(),
        }
    }

    /// 変更前の名前。変更でなければ空
    pub fn old_name(&self) -> String {
        self.before.as_ref().map(|b| name_of(&b.summary)).unwrap_or_default()
    }

    /// `2027-06-13` の形。決まっていなければ空
    pub fn date(&self) -> String {
        match (&self.draft.body, &self.before) {
            (Some(body), _) => body.date.map(|d| d.to_string()).unwrap_or_default(),
            (None, Some(before)) => before.date.clone(),
            _ => String::new(),
        }
    }

    /// 借方の合計。借方に空いた金額があれば、貸方の合計。どちらも決まっていなければ0
    pub fn total(&self) -> i64 {
        let sum = |side| {
            let amounts = self.lines.iter().filter(move |l| l.side == side).map(|l| l.amount);
            amounts.clone().all(|a| a > 0).then(|| amounts.sum()).filter(|sum| *sum > 0)
        };
        sum(Side::Debit).or(sum(Side::Credit)).unwrap_or(0)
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
