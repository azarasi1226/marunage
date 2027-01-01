use super::DraftBody;
use crate::{Action, EntryNo, Error, Reason, Result, Rev, Title};
use std::collections::HashSet;

/// 保存する下書き
pub struct NewDraft {
    action: Action,
    /// 直す仕訳の番号と版。追加なら `None`
    target: Option<(EntryNo, Rev)>,
    /// 削除のときだけ `None`
    body: Option<DraftBody>,
    reason: Reason,
    /// もとになった明細の行
    item: Option<i64>,
}

impl NewDraft {
    pub fn create(body: DraftBody, reason: Reason) -> Self {
        Self::new(Action::Create, None, Some(body), reason)
    }

    /// `rev` は案を作るときに見ていた版
    pub fn update(no: EntryNo, rev: Rev, body: DraftBody, reason: Reason) -> Self {
        Self::new(Action::Update, Some((no, rev)), Some(body), reason)
    }

    pub fn delete(no: EntryNo, rev: Rev, reason: Reason) -> Self {
        Self::new(Action::Delete, Some((no, rev)), None, reason)
    }

    fn new(action: Action, target: Option<(EntryNo, Rev)>, body: Option<DraftBody>, reason: Reason) -> Self {
        Self { action, target, body, reason, item: None }
    }

    /// 明細の行から作った案にする
    pub(crate) fn of_item(self, item: i64) -> Self {
        Self { item: Some(item), ..self }
    }

    pub fn item(&self) -> Option<i64> {
        self.item
    }
    pub fn action(&self) -> Action {
        self.action
    }
    pub fn target(&self) -> Option<(EntryNo, Rev)> {
        self.target
    }
    pub fn body(&self) -> Option<&DraftBody> {
        self.body.as_ref()
    }
    pub fn reason(&self) -> &str {
        self.reason.as_str()
    }
}

/// 保存する下書きのまとまり。題名と、1件以上の案が要る。同じ仕訳への案は1つだけ
pub struct NewDraftSet {
    year: u16,
    title: Title,
    drafts: Vec<NewDraft>,
}

impl NewDraftSet {
    /// `year` は、日付の決まっていない案を、どの年の分とするか
    pub fn new(year: u16, title: Title, drafts: Vec<NewDraft>) -> Result<Self> {
        if drafts.is_empty() {
            return Err(Error::Empty);
        }
        let mut targets = HashSet::new();
        for (no, _) in drafts.iter().filter_map(NewDraft::target) {
            if !targets.insert(no) {
                return Err(Error::SameEntry(no));
            }
        }
        Ok(Self { year, title, drafts })
    }
    pub fn year(&self) -> u16 {
        self.year
    }
    pub fn title(&self) -> &str {
        self.title.as_str()
    }
    pub fn drafts(&self) -> &[NewDraft] {
        &self.drafts
    }
}
