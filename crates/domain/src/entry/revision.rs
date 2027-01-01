use super::EntryBody;
use crate::{Date, EntryNo, Reason, Result, Rev, check_open};

/// 仕訳にした操作。1回ごとに版が1つ増える
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// 作成
    Create,
    /// 変更
    Update,
    /// 削除。版を足すだけで、前の内容は残る
    Delete,
    /// 復元。消した仕訳を元に戻す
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
    pub target: Option<(EntryNo, Rev)>,
    pub action: Action,
    /// 削除のときだけ `None`
    pub body: Option<EntryBody>,
    pub reason: Option<Reason>,
}

/// 版を足した結果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recorded {
    pub no: EntryNo,
    /// 仕訳が変わったので却下した、その仕訳への下書きの数
    pub rejected: usize,
}

impl Revision {
    pub fn create(body: EntryBody) -> Self {
        Self { opening: false, target: None, action: Action::Create, body: Some(body), reason: None }
    }

    pub fn update(no: EntryNo, rev: Rev, body: EntryBody, reason: Option<Reason>) -> Self {
        Self::change(no, rev, Action::Update, Some(body), reason)
    }

    pub fn delete(no: EntryNo, rev: Rev, reason: Option<Reason>) -> Self {
        Self::change(no, rev, Action::Delete, None, reason)
    }

    pub fn restore(no: EntryNo, rev: Rev, body: EntryBody) -> Self {
        Self::change(no, rev, Action::Restore, Some(body), None)
    }

    /// 締めた年には足せず、締めた年から動かすことも、消すこともできない。
    /// `old` は今の日付、`through` は締めている一番新しい年
    pub fn check_open(&self, old: Option<Date>, through: Option<u16>) -> Result<()> {
        let new = self.body.as_ref().map(EntryBody::date);
        new.into_iter().chain(old).try_for_each(|date| check_open(through, date.year()))
    }

    fn change(no: EntryNo, rev: Rev, action: Action, body: Option<EntryBody>, reason: Option<Reason>) -> Self {
        Self { opening: false, target: Some((no, rev)), action, body, reason }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::sample::{account, no};
    use crate::{Amount, Error, Line, Side, Summary};

    #[test]
    fn closed_years_stay_as_they_are() {
        let date = |year| Date::new(year, 6, 13).unwrap();
        let line = |side, id| Line::new(side, account(id), Amount::new(5).unwrap());
        let body = |year| {
            EntryBody::new(
                date(year),
                Summary::new("電気代").unwrap(),
                None,
                vec![line(Side::Debit, 1), line(Side::Credit, 2)],
            )
            .unwrap()
        };
        let (closed, open) = (Some(date(2027)), Some(date(2028)));
        let check = |new: Revision, old| new.check_open(old, Some(2027));
        assert_eq!(check(Revision::create(body(2027)), None), Err(Error::Closed(2027)));
        assert_eq!(check(Revision::create(body(2028)), None), Ok(()));
        assert_eq!(check(Revision::update(no(1), Rev::FIRST, body(2028), None), closed), Err(Error::Closed(2027)));
        assert_eq!(check(Revision::update(no(1), Rev::FIRST, body(2027), None), open), Err(Error::Closed(2027)));
        assert_eq!(check(Revision::delete(no(1), Rev::FIRST, None), closed), Err(Error::Closed(2027)));
        assert_eq!(check(Revision::delete(no(1), Rev::FIRST, None), open), Ok(()));
        assert_eq!(Revision::create(body(2020)).check_open(None, None), Ok(()));
    }
}
