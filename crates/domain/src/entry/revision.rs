use super::EntryBody;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Create,
    Update,
    Delete,
    Restore,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Create => "作成",
            Self::Update => "変更",
            Self::Delete => "削除",
            Self::Restore => "復元",
        }
    }
}

/// 帳簿に足す1つの版
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    /// 使い始めの残高か。ふつうの仕訳とは互いに直せない
    pub opening: bool,
    /// 直す仕訳の番号と、見ていた版。新しい仕訳なら `None`
    pub target: Option<(i64, i64)>,
    pub action: Action,
    /// 削除のときだけ `None`
    pub body: Option<EntryBody>,
    pub reason: Option<String>,
}

impl Revision {
    pub fn create(body: EntryBody) -> Self {
        Self { opening: false, target: None, action: Action::Create, body: Some(body), reason: None }
    }

    pub fn update(no: i64, rev: i64, body: EntryBody, reason: &str) -> Self {
        Self::change(no, rev, Action::Update, Some(body), reason)
    }

    pub fn delete(no: i64, rev: i64, reason: &str) -> Self {
        Self::change(no, rev, Action::Delete, None, reason)
    }

    pub fn restore(no: i64, rev: i64, body: EntryBody) -> Self {
        Self::change(no, rev, Action::Restore, Some(body), "")
    }

    fn change(no: i64, rev: i64, action: Action, body: Option<EntryBody>, reason: &str) -> Self {
        let reason = Some(reason.trim()).filter(|r| !r.is_empty()).map(str::to_owned);
        Self { opening: false, target: Some((no, rev)), action, body, reason }
    }
}
