//! 取り込んだ明細。1行が、下書き1件のもとになる。
use crate::{
    Account, Amount, Date, DraftBody, DraftLine, Error, Kind, NewDraft, NewDraftSet, Result, Side, text::without_dates,
};

mod layout;
mod repository;
pub use layout::{Layout, MoneyColumns};
pub use repository::SourceRepository;

/// 明細の1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceItem {
    /// まだ保存していなければ0
    pub id: i64,
    /// ファイルの中で何行目か
    pub row: i64,
    pub date: Date,
    pub amount: Amount,
    /// 出ていったお金か
    pub out: bool,
    /// 明細の原文
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceState {
    /// まだ仕分けていない
    Waiting,
    Sorted,
    /// 仕分けた下書きを、全部却下した
    Rejected,
}

/// 1つのファイルから読んだ明細
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// まだ保存していなければ0
    pub id: i64,
    pub name: String,
    /// 中身の照合値。同じファイルを見つけるために使う
    pub digest: String,
    /// どの口座やカードの明細か。決まっていなければ0
    pub account_id: i64,
    pub items: Vec<SourceItem>,
    /// 日付か金額の、片方しか読めなかった行の数
    pub unread: usize,
    pub state: SourceState,
}

/// 同じ相手への、同じ向きの明細。科目はこのまとまりごとに決める
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceGroup<'a> {
    pub key: String,
    pub items: Vec<&'a SourceItem>,
}

/// まとまりに付ける科目と摘要
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sorting {
    /// 分からなければ0
    pub account_id: i64,
    pub summary: String,
    pub reason: String,
}

impl Source {
    pub fn new(name: &str, digest: &str, layout: &Layout, rows: &[Vec<String>]) -> Result<Self> {
        let (items, unread) = layout.read(rows);
        if items.is_empty() {
            return Err(Error::NotStatement);
        }
        let (name, digest) = (name.into(), digest.into());
        Ok(Self { id: 0, name, digest, account_id: 0, items, unread, state: SourceState::Waiting })
    }

    /// どの口座の明細かを決める
    pub fn choose_account(&mut self, account: &Account) -> Result<()> {
        if self.state != SourceState::Waiting {
            return Err(Error::SameFile);
        }
        if !matches!(account.kind, Kind::Asset | Kind::Liability) {
            return Err(Error::NotWallet);
        }
        self.account_id = account.id;
        Ok(())
    }

    /// 同じファイルを選び直した。全部却下したあとなら、もう一度仕分けられる
    pub fn reopen(&mut self) -> Result<()> {
        if self.state != SourceState::Rejected {
            return Err(Error::SameFile);
        }
        self.state = SourceState::Waiting;
        Ok(())
    }

    /// 最初の日と最後の日
    pub fn period(&self) -> Option<(Date, Date)> {
        let dates = || self.items.iter().map(|i| i.date);
        dates().min().zip(dates().max())
    }

    /// 出てきた順に並べる
    pub fn groups(&self) -> Vec<SourceGroup<'_>> {
        let mut groups: Vec<SourceGroup> = vec![];
        for item in &self.items {
            let key = item.key();
            match groups.iter_mut().find(|g| g.key == key && g.items[0].out == item.out) {
                Some(group) => group.items.push(item),
                None => groups.push(SourceGroup { key, items: vec![item] }),
            }
        }
        groups
    }

    /// 1行ずつ、追加の下書きにする。`sortings` は [`Self::groups`] と同じ並び
    pub fn drafts(&self, title: &str, sortings: &[Sorting]) -> Result<NewDraftSet> {
        if self.state != SourceState::Waiting {
            return Err(Error::SameFile);
        }
        if self.account_id == 0 {
            return Err(Error::NoWallet);
        }
        let groups = self.groups();
        if groups.len() != sortings.len() {
            return Err(Error::Conflict);
        }
        let mut drafts = vec![];
        for (group, sorting) in groups.iter().zip(sortings) {
            for item in &group.items {
                drafts.push((item.row, self.draft(item, sorting)?));
            }
        }
        drafts.sort_by_key(|(row, _)| *row);
        NewDraftSet::new(title, drafts.into_iter().map(|(_, d)| d).collect())
    }

    fn draft(&self, item: &SourceItem, sorting: &Sorting) -> Result<NewDraft> {
        // 口座と同じ科目では仕訳にならないので、本人に選んでもらう
        let other = if sorting.account_id == self.account_id { 0 } else { sorting.account_id };
        let (debit, credit) = if item.out { (other, self.account_id) } else { (self.account_id, other) };
        let line = |side, account_id| DraftLine { side, account_id, amount: Some(item.amount) };
        let body = DraftBody {
            date: Some(item.date),
            summary: sorting.summary.trim().into(),
            partner: String::new(),
            lines: vec![line(Side::Debit, debit), line(Side::Credit, credit)],
        };
        Ok(NewDraft::create(body, &sorting.reason)?.of_item(item.id))
    }
}

impl SourceItem {
    /// 同じ相手かを見分ける。店の番号や日付が変わっても同じにする
    pub fn key(&self) -> String {
        source_key(&self.text)
    }
}

/// 明細の原文から、数字や記号を除く
pub fn source_key(text: &str) -> String {
    let key: String = without_dates(text).to_lowercase().chars().filter(|c| c.is_alphabetic()).collect();
    if key.is_empty() { text.trim().into() } else { key }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> Source {
        let rows = [
            ["2027/1/5", "ｾﾌﾞﾝ 001", "500", ""],
            ["2027/1/6", "カ)ヤマダ", "", "30000"],
            ["2027/1/7", "ｾﾌﾞﾝ 002", "300", ""],
        ];
        let rows: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|c| (*c).into()).collect()).collect();
        let layout = Layout { date: vec![0], text: vec![1], money: MoneyColumns::Split { out: 2, into: 3 } };
        Source::new("a.csv", "x", &layout, &rows).unwrap()
    }

    #[test]
    fn rows_become_drafts_in_order() {
        let mut s = source();
        let groups: Vec<_> = s.groups().iter().map(|g| g.items.len()).collect();
        assert_eq!(groups, [2, 1]);
        let sorting = |account_id| Sorting { account_id, summary: "a".into(), reason: "r".into() };
        let all = [sorting(7), sorting(9)];
        assert_eq!(s.drafts("t", &all).err(), Some(Error::NoWallet));
        s.account_id = 9;
        let set = s.drafts("t", &all).unwrap();
        let sides: Vec<_> = set
            .drafts()
            .iter()
            .map(|d| {
                let l = &d.body().unwrap().lines;
                (l[0].account_id, l[1].account_id, l[0].amount.unwrap().yen())
            })
            .collect();
        // 入金の相手が口座と同じ科目になっているので、空ける
        assert_eq!(sides, [(7, 9, 500), (9, 0, 30000), (7, 9, 300)]);
    }

    #[test]
    fn a_file_is_sorted_once() {
        let mut s = source();
        assert_eq!(s.reopen(), Err(Error::SameFile));
        s.state = SourceState::Rejected;
        s.reopen().unwrap();
        s.state = SourceState::Sorted;
        assert_eq!((s.reopen(), s.drafts("t", &[]).err()), (Err(Error::SameFile), Some(Error::SameFile)));
    }
}
