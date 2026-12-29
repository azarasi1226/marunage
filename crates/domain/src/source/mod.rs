//! 取り込んだ明細と領収書。明細の1行や領収書の1枚が、下書き1件のもとになる。
use crate::{
    Account, Amount, Date, DraftBody, DraftLine, Error, Kind, NewDraft, Result, Role, Side, check_open, role_id,
    text::without_dates,
};

mod layout;
mod paper;
mod repository;
pub use layout::{Layout, MoneyColumns};
pub use paper::{PaperRow, PaperStatement};
pub use repository::SourceRepository;

/// 領収書の日付が、今年から何年前まで離れていてもよいか
const RECENT: u16 = 2;

/// 明細の1行か、領収書の1枚
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceItem {
    /// まだ保存していなければ0
    pub id: i64,
    /// ファイルの中で何行目か
    pub row: i64,
    /// 領収書では、読めないことがある
    pub date: Option<Date>,
    pub amount: Option<Amount>,
    /// 出ていったお金か
    pub out: bool,
    /// 明細の原文
    pub text: String,
    /// もう下書きにしたか。下書きを全部却下したファイルでは、もう一度仕分けられるので `false`
    pub done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    /// 銀行やカードの明細
    Csv,
    /// 電気やガスなどの、料金の一覧
    Bill,
    /// 領収書かレシート
    Receipt,
}

/// 紙から読んだ、領収書の1枚
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub date: Option<Date>,
    pub total: Option<Amount>,
    /// 店の名前と、買ったもの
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

/// 1つのファイルから読んだもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// まだ保存していなければ0
    pub id: i64,
    pub kind: SourceKind,
    pub name: String,
    /// 領収書の画像の場所。明細なら空
    pub path: String,
    /// 中身の照合値。同じファイルを見つけるために使う
    pub digest: String,
    /// どの口座やカードの明細か。領収書なら、払ったところ。決まっていなければ0
    pub account_id: i64,
    pub items: Vec<SourceItem>,
    /// 日付か金額の、片方しか読めなかった行の数
    pub unread: usize,
    /// 使い始めより前なので除いた行の数
    pub old: usize,
    /// 紙の明細で、残高か合計と合わないところがあるか
    pub doubt: bool,
    pub state: SourceState,
}

/// 同じ相手への、同じ向きの明細。科目はこのまとまりごとに決める
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceGroup<'a> {
    pub key: String,
    pub items: Vec<&'a SourceItem>,
}

/// まとまりに付ける科目と摘要と取引先
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sorting {
    /// 分からなければ0
    pub account_id: i64,
    pub summary: String,
    /// 分からなければ空
    pub partner: String,
    pub reason: String,
}

impl Source {
    /// 1つのファイルに、表がいくつ並んでいてもよい
    pub fn from_tables(
        kind: SourceKind,
        name: &str,
        digest: &str,
        tables: &[Layout],
        rows: &[Vec<String>],
    ) -> Result<Self> {
        let (mut items, mut unread) = (vec![], 0);
        for table in tables {
            // 次の表には入らない
            let next = tables.iter().map(|t| t.rows.0).filter(|from| *from > table.rows.0).min();
            let (read, bad) = table.to_end(rows, next.unwrap_or(usize::MAX)).read(rows);
            items.extend(read);
            unread += bad;
        }
        // 表の範囲が重なっていても、同じ行を2回数えない
        items.sort_by_key(|i: &SourceItem| i.row);
        items.dedup_by_key(|i| i.row);
        if items.is_empty() {
            return Err(Error::NotStatement);
        }
        Ok(Self { unread, ..Self::waiting(kind, name, digest, items) })
    }

    /// 使い始めの年より前の行を除く
    pub fn drop_before(&mut self, year: u16) -> Result<()> {
        let all = self.items.len();
        self.items.retain(|i| i.date.is_none_or(|d| d.year() >= year));
        self.old += all - self.items.len();
        if self.items.is_empty() { Err(Error::OldRows) } else { Ok(()) }
    }

    /// 何年も前や先の日付は、読み違いかもしれないので空ける。紙の日付は内容に残す
    pub fn from_receipts(name: &str, digest: &str, path: &str, receipts: Vec<Receipt>, today: Date) -> Result<Self> {
        if receipts.is_empty() {
            return Err(Error::NoReceipt);
        }
        let item = |(i, r): (usize, Receipt)| {
            let mut text = r.text.trim().to_owned();
            if text.is_empty() {
                text = "領収書".into();
            }
            let date = r.date.filter(|d| *d <= today && d.year() + RECENT >= today.year());
            if let (Some(paper), None) = (r.date, date) {
                text = format!("{text} (紙の日付は{paper})");
            }
            SourceItem { id: 0, row: i as i64 + 1, date, amount: r.total, out: true, text, done: false }
        };
        let items = receipts.into_iter().enumerate().map(item).collect();
        Ok(Self { path: path.into(), ..Self::waiting(SourceKind::Receipt, name, digest, items) })
    }

    /// 写真やPDFの明細
    pub fn from_statement(
        kind: SourceKind,
        name: &str,
        digest: &str,
        statement: &PaperStatement,
        today: Date,
    ) -> Result<Self> {
        let (items, unread) = statement.read(today);
        if items.is_empty() {
            return Err(Error::NotStatement);
        }
        let doubt = statement.is_doubtful();
        Ok(Self { unread, doubt, ..Self::waiting(kind, name, digest, items) })
    }

    fn waiting(kind: SourceKind, name: &str, digest: &str, items: Vec<SourceItem>) -> Self {
        Self {
            id: 0,
            kind,
            name: name.into(),
            path: String::new(),
            digest: digest.into(),
            account_id: 0,
            items,
            unread: 0,
            old: 0,
            doubt: false,
            state: SourceState::Waiting,
        }
    }

    /// 何で払ったかを決める。個人の財布、口座、カードなら事業主借
    pub fn choose_account(&mut self, account: &Account) -> Result<()> {
        if self.state != SourceState::Waiting {
            return Err(Error::SameFile);
        }
        if account.role != Some(Role::OwnerLoan) && !matches!(account.kind, Kind::Asset | Kind::Liability) {
            return Err(Error::NotWallet);
        }
        self.account_id = account.id;
        Ok(())
    }

    /// 同じファイルを選び直した。全部却下したか、締めていて残した行を今は取り込めるなら、もう一度仕分けられる。
    /// `through` は、締めている一番新しい年
    pub fn reopen(&mut self, through: Option<u16>) -> Result<()> {
        let left = self.state == SourceState::Sorted && self.items.iter().any(|i| i.is_open(through));
        if self.state != SourceState::Rejected && !left {
            return Err(Error::SameFile);
        }
        self.state = SourceState::Waiting;
        Ok(())
    }

    /// 仕分ける行だけにする。締めた年の行と、もう下書きにした行は残しておく
    pub fn take_open(&mut self, through: Option<u16>) -> Result<()> {
        let closed = self.items.iter().find_map(|i| i.closed_year(through));
        self.items.retain(|i| i.is_open(through));
        if self.items.is_empty() { Err(closed.map_or(Error::SameFile, Error::Closed)) } else { Ok(()) }
    }

    /// 最初の日と最後の日。1つも読めていなければ `None`
    pub fn period(&self) -> Option<(Date, Date)> {
        let dates = || self.items.iter().filter_map(|i| i.date);
        dates().min().zip(dates().max())
    }

    /// 出てきた順に並べる。領収書は、同じ店でも買ったものが違うので、1枚ずつにする
    pub fn groups(&self) -> Vec<SourceGroup<'_>> {
        let mut groups: Vec<SourceGroup> = vec![];
        for item in &self.items {
            let key = item.key();
            let same = |g: &SourceGroup| self.kind != SourceKind::Receipt && g.key == key && g.items[0].out == item.out;
            match groups.iter_mut().find(|g| same(g)) {
                Some(group) => group.items.push(item),
                None => groups.push(SourceGroup { key, items: vec![item] }),
            }
        }
        groups
    }

    /// 1行ずつ、追加の下書きにする。`sortings` は [`Self::groups`] と同じ並び
    pub fn drafts(&self, sortings: &[Sorting], accounts: &[Account]) -> Result<Vec<NewDraft>> {
        if self.state != SourceState::Waiting {
            return Err(Error::SameFile);
        }
        if self.account_id == 0 {
            return Err(Error::NoWallet);
        }
        // 個人の口座に入ったお金は、事業主貸にする
        let own = accounts.iter().any(|a| a.id == self.account_id && a.role == Some(Role::OwnerLoan));
        let into = if own { role_id(accounts, Role::OwnerDraw)? } else { self.account_id };
        let groups = self.groups();
        if groups.len() != sortings.len() {
            return Err(Error::Conflict);
        }
        let mut drafts = vec![];
        for (group, sorting) in groups.iter().zip(sortings) {
            for item in &group.items {
                drafts.push((item.row, self.draft(item, sorting, into)?));
            }
        }
        drafts.sort_by_key(|(row, _)| *row);
        Ok(drafts.into_iter().map(|(_, d)| d).collect())
    }

    fn draft(&self, item: &SourceItem, sorting: &Sorting, into: i64) -> Result<NewDraft> {
        let wallet = if item.out { self.account_id } else { into };
        // 口座と同じ科目では仕訳にならないので、本人に選んでもらう
        let other = if sorting.account_id == wallet { 0 } else { sorting.account_id };
        let (debit, credit) = if item.out { (other, wallet) } else { (wallet, other) };
        let line = |side, account_id| DraftLine { side, account_id, amount: item.amount };
        let body = DraftBody {
            date: item.date,
            summary: sorting.summary.trim().into(),
            partner: sorting.partner.trim().into(),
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

    /// 締めた年の行なら、その年。日付が読めていなければ `None`
    fn closed_year(&self, through: Option<u16>) -> Option<u16> {
        self.date.map(Date::year).filter(|y| check_open(through, *y).is_err())
    }

    fn is_open(&self, through: Option<u16>) -> bool {
        !self.done && self.closed_year(through).is_none()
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
        let layout = Layout {
            rows: (1, 3),
            label: String::new(),
            date: vec![0],
            text: vec![1],
            money: MoneyColumns::Split { out: 2, into: 3 },
        };
        Source::from_tables(SourceKind::Csv, "a.csv", "x", &[layout], &rows).unwrap()
    }

    #[test]
    fn rows_become_drafts_in_order() {
        let mut s = source();
        let groups: Vec<_> = s.groups().iter().map(|g| g.items.len()).collect();
        assert_eq!(groups, [2, 1]);
        let sorting =
            |account_id| Sorting { account_id, summary: "a".into(), partner: " 店 ".into(), reason: "r".into() };
        let all = [sorting(7), sorting(9)];
        assert_eq!(s.drafts(&all, &[]).err(), Some(Error::NoWallet));
        s.account_id = 9;
        let set = s.drafts(&all, &[]).unwrap();
        let sides: Vec<_> = set
            .iter()
            .map(|d| {
                let l = &d.body().unwrap().lines;
                (l[0].account_id, l[1].account_id, l[0].amount.unwrap().yen())
            })
            .collect();
        assert!(set.iter().all(|d| d.body().unwrap().partner == "店"));
        // 入金の相手が口座と同じ科目になっているので、空ける
        assert_eq!(sides, [(7, 9, 500), (9, 0, 30000), (7, 9, 300)]);
    }

    #[test]
    fn a_file_is_sorted_once() {
        let mut s = source();
        assert_eq!(s.reopen(None), Err(Error::SameFile));
        s.state = SourceState::Rejected;
        s.reopen(None).unwrap();
        s.state = SourceState::Sorted;
        s.items.iter_mut().for_each(|i| i.done = true);
        assert_eq!((s.reopen(None), s.drafts(&[], &[]).err()), (Err(Error::SameFile), Some(Error::SameFile)));
    }

    #[test]
    fn rows_of_closed_years_wait() {
        let mut s = source();
        s.items[2].date = Date::new(2028, 1, 7).ok();
        let mut shut = s.clone();
        assert_eq!(shut.take_open(Some(2028)), Err(Error::Closed(2027)));
        let mut open = s.clone();
        open.take_open(Some(2027)).unwrap();
        assert_eq!(open.items.iter().map(|i| i.row).collect::<Vec<_>>(), [s.items[2].row]);
        // 締めを外すと、残した行だけを仕分けられる
        s.items[2].done = true;
        s.state = SourceState::Sorted;
        assert_eq!(s.reopen(Some(2027)), Err(Error::SameFile));
        s.reopen(None).unwrap();
        s.take_open(None).unwrap();
        assert_eq!(s.items.len(), 2);
    }

    #[test]
    fn doubtful_dates_of_receipts_are_left_blank() {
        let date = |y| Date::new(y, 5, 13).ok();
        let receipt = |date, text: &str| Receipt { date, total: Amount::new(100).ok(), text: text.into() };
        let all = vec![receipt(date(2027), "a"), receipt(date(2005), "b"), receipt(date(2028), ""), receipt(None, "")];
        let today = Date::new(2027, 12, 1).unwrap();
        let s = Source::from_receipts("a.jpg", "x", "", all, today).unwrap();
        let shown: Vec<_> = s.items.iter().map(|i| (i.date, i.text.as_str())).collect();
        let blank = |text| (None, text);
        assert_eq!(
            shown,
            [
                (date(2027), "a"),
                blank("b (紙の日付は2005-05-13)"),
                blank("領収書 (紙の日付は2028-05-13)"),
                blank("領収書")
            ]
        );
        assert_eq!(s.groups().len(), 4);
        assert_eq!(Source::from_receipts("a.jpg", "x", "", vec![], today), Err(Error::NoReceipt));
    }
}
