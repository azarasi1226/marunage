use super::DraftBody;
use crate::{Action, EntryNo, Error, Reason, Result, Rev, Revision};
use std::collections::HashSet;

/// 日付がこの日数まで離れていても、登録済みかもしれないとみなす。
/// 明細の日付は、買った日や引き落とし日より少し遅れることがある
pub const TWIN_DAYS: i64 = 3;

/// チャットのAIが作ったり直したりできるのは、そのチャットの年 `only` だけ
pub fn check_year(only: u16, year: u16) -> Result<()> {
    if year == only { Ok(()) } else { Err(Error::OnlyYear(only)) }
}

/// 承認待ちの下書き
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub id: i64,
    pub action: Action,
    /// 直す仕訳の番号と版。追加なら `None`
    pub target: Option<(EntryNo, Rev)>,
    /// 変更後の内容。削除なら `None`
    pub body: Option<DraftBody>,
    pub reason: Reason,
    /// もう帳簿に登録済みかもしれない仕訳の番号。日付の順。追加の案だけにある。別の支払いだとユーザーが決めた仕訳は除く
    pub twins: Vec<EntryNo>,
    /// 事業主貸と事業主借だけの案。個人の口座の、私用の支払いなど
    pub private: bool,
    /// 同じ領収書かもしれない、同じまとまりのほかの下書きの番号。全部入れるとユーザーが決めれば空
    pub copies: Vec<i64>,
}

impl Draft {
    /// 直す内容。削除の案にはない
    pub fn editable(&self) -> Result<&DraftBody> {
        self.body.as_ref().ok_or(Error::DeleteDraft)
    }

    /// 承認できない理由。承認できるなら `None`
    pub fn problem(&self) -> Option<Error> {
        self.revision().err()
    }

    fn revision(&self) -> Result<Revision> {
        if self.private {
            return Err(Error::Private);
        }
        if let Some(no) = self.twins.first() {
            return Err(Error::Twin(*no));
        }
        if !self.copies.is_empty() {
            return Err(Error::SameReceipt(self.copies.len() + 1));
        }
        Ok(Revision {
            opening: false,
            target: self.target,
            action: self.action,
            body: self.body.as_ref().map(DraftBody::complete).transpose()?,
            reason: Some(self.reason.clone()),
        })
    }
}

/// まとめて承認する下書きを、帳簿に足す版にする。同じ仕訳への案は1つだけ選べる
pub fn approve_all<'a>(seen: &[&'a Draft]) -> Result<Vec<(&'a Draft, Revision)>> {
    if seen.is_empty() {
        return Err(Error::Empty);
    }
    let mut targets = HashSet::new();
    for (no, _) in seen.iter().filter_map(|d| d.target) {
        if !targets.insert(no) {
            return Err(Error::SameEntry(no));
        }
    }
    seen.iter().map(|d| Ok((*d, d.revision()?))).collect()
}
