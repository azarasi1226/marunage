//! 決算書と総勘定元帳。金額は保存せず、毎回仕訳から計算する。
use crate::{
    Account, Action, Error, Ledger, LineView, NewRevision, Repository, Result, Side, half_width, parse_amount,
};
use domain::{Amount, Balances, Date, EntryBody, Line, Role, carry_over, private_share};

/// 科目の番号と、仕事で使う割合(35%なら3500)
pub type Ratio = (i64, u16);

/// 使い始めの残高。まだ入れていなければ `rev` は0で、`items` は空
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opening {
    /// 見ていた版。直すときにそのまま返す
    pub rev: i64,
    pub year: u16,
    /// 科目の番号と、打ったままの金額。元入金は入れない
    pub items: Vec<(i64, String)>,
}

pub trait BooksRepository {
    /// その年の、科目ごとの「借方 − 貸方」。使い始めの残高は含めない
    fn totals(&self, year: u16) -> Result<Balances>;
    /// 一番古い仕訳の年。使い始めの残高は含めない
    fn first_year(&self) -> Result<Option<u16>>;
    /// その年に効いている割合。その年に決めていなければ、前の年のものを引き継ぐ
    fn ratios(&self, year: u16) -> Result<Vec<Ratio>>;
    /// 締めた年なら [`Error::Closed`]
    fn set_ratio(&mut self, year: u16, ratio: Ratio) -> Result<()>;
    /// 締めている一番新しい年。それより前の年も、すべて締めた扱いになる
    fn closed_through(&self) -> Result<Option<u16>>;
    /// その年を最後に締めたときの、翌年に移す残高。締めを外したあとも残る
    fn last_closing(&self, year: u16) -> Result<Option<Balances>>;
    fn close(&mut self, year: u16, next: &Balances) -> Result<()>;
    /// その年から後の締めを全部外し、外した年を返す
    fn reopen(&mut self, from: u16) -> Result<Vec<u16>>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoKind {
    /// 家事按分
    Share,
    /// 使い始めの残高
    Opening,
    /// 前の年からの繰り越し
    CarryOver,
}

/// 自動で計算した仕訳。保存しない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoEntry {
    pub kind: AutoKind,
    pub date: String,
    pub lines: Vec<LineView>,
    /// 家事按分のもとにした、1年の合計と、仕事で使う割合
    pub share: Option<(i64, u16)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Balance {
    pub account: Account,
    /// 年初の残高。収益と費用は0
    pub opening: i64,
    pub amount: i64,
}

/// 1年分の決算書のもと
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Books {
    /// 金額のある科目だけを、科目の並び順で返す
    pub balances: Vec<Balance>,
    /// 売上などの合計 − 費用の合計。青色申告特別控除を引く前
    pub profit: i64,
    /// 前の年を締めていないので、年初の残高がまだ変わるかもしれない
    pub provisional: bool,
    /// 日付の古い順
    pub auto: Vec<AutoEntry>,
}

/// 前に締めたときから変わった、翌年に移す残高。符号は [`Balance`] と同じ
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub account: Account,
    pub before: i64,
    pub after: i64,
}

/// 総勘定元帳の1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
    /// 仕訳の番号。自動の仕訳なら `None`
    pub no: Option<i64>,
    /// 自動の仕訳なら、[`Books::auto`] の中の番号
    pub auto: Option<usize>,
    pub date: String,
    pub summary: String,
    /// 反対側の科目
    pub others: Vec<String>,
    pub debit: i64,
    pub credit: i64,
    pub balance: i64,
}

struct Share {
    account_id: i64,
    total: i64,
    business_bp: u16,
    private: i64,
}

struct Year {
    accounts: Vec<Account>,
    opening: Balances,
    first: bool,
    /// 年初の残高が、締めていない年から計算したものか
    provisional: bool,
    totals: Balances,
    shares: Vec<Share>,
}

impl Year {
    fn role(&self, role: Role) -> Result<i64> {
        role_id(&self.accounts, role)
    }

    /// 翌年に移す残高
    fn next(&self) -> Result<Balances> {
        let about = |id| self.accounts.iter().find(|a| a.id == id).map(|a| (a.kind, a.role));
        Ok(carry_over(&self.closing()?, about, self.role(Role::Capital)?))
    }

    /// 家事按分のあとの、年末の残高
    fn closing(&self) -> Result<Balances> {
        let mut closing = self.opening.clone();
        for (id, n) in &self.totals {
            *closing.entry(*id).or_default() += n;
        }
        let draw = self.role(Role::OwnerDraw)?;
        for Share { account_id, private, .. } in &self.shares {
            *closing.entry(*account_id).or_default() -= private;
            *closing.entry(draw).or_default() += private;
        }
        Ok(closing)
    }

    fn line(&self, id: i64, net: i64) -> Result<LineView> {
        let account = self.accounts.iter().find(|a| a.id == id).ok_or(Error::UnknownAccount)?;
        Ok(LineView {
            side: if net > 0 { Side::Debit } else { Side::Credit },
            account_id: id,
            account_name: account.name.clone(),
            amount: net.abs(),
        })
    }

    fn auto(&self, year: u16) -> Result<Vec<AutoEntry>> {
        let mut list = vec![];
        if !self.opening.is_empty() {
            let mut lines = vec![];
            for a in &self.accounts {
                if let Some(net) = self.opening.get(&a.id).filter(|n| **n != 0) {
                    lines.push(self.line(a.id, *net)?);
                }
            }
            lines.sort_by_key(|l| l.side == Side::Credit);
            let kind = if self.first { AutoKind::Opening } else { AutoKind::CarryOver };
            list.push(AutoEntry { kind, date: format!("{year}-01-01"), lines, share: None });
        }
        let draw = self.role(Role::OwnerDraw)?;
        for s in &self.shares {
            let mut lines = vec![self.line(draw, s.private)?, self.line(s.account_id, -s.private)?];
            lines.sort_by_key(|l| l.side == Side::Credit);
            let share = Some((s.total, s.business_bp));
            list.push(AutoEntry { kind: AutoKind::Share, date: format!("{year}-12-31"), lines, share });
        }
        Ok(list)
    }
}

fn role_id(accounts: &[Account], role: Role) -> Result<i64> {
    accounts.iter().find(|a| a.role == Some(role)).map(|a| a.id).ok_or(Error::UnknownAccount)
}

fn load(repo: &dyn Repository, year: u16) -> Result<Year> {
    let accounts = repo.accounts()?;
    let shares = |year, totals: &Balances| -> Result<Vec<Share>> {
        let ratios = repo.ratios(year)?;
        let share = |(account_id, business_bp): Ratio| {
            let total = totals.get(&account_id).copied().unwrap_or(0);
            Share { account_id, total, business_bp, private: private_share(total, business_bp) }
        };
        Ok(ratios.into_iter().map(share).filter(|s| s.private != 0).collect())
    };
    let mut opening = Balances::new();
    let saved = repo.opening()?.filter(|e| e.action != Action::Delete);
    for l in saved.iter().flat_map(|e| &e.lines) {
        *opening.entry(l.account_id).or_default() += if l.side == Side::Debit { l.amount } else { -l.amount };
    }
    let start = match &saved {
        Some(e) => Some(year_of(&e.date)?),
        None => repo.first_year()?,
    };
    // 使い始めの年から1年ずつ繰り越して、その年の年初の残高を作る
    let start = start.unwrap_or(year);
    if year < start {
        opening.clear();
    }
    let mut from = start;
    // 締めた年があれば、そのとき保存した残高から始める
    if let Some(closed) = repo.closed_through()?.map(|y| y.min(year.saturating_sub(1))).filter(|y| *y >= start) {
        opening = repo.last_closing(closed)?.ok_or_else(|| Error::Storage("締めた残高がありません".into()))?;
        from = closed + 1;
    }
    let provisional = from < year;
    for y in from..year {
        let totals = repo.totals(y)?;
        let shares = shares(y, &totals)?;
        let past = Year { accounts: accounts.clone(), opening, first: false, provisional, totals, shares };
        opening = past.next()?;
    }
    let totals = repo.totals(year)?;
    let shares = shares(year, &totals)?;
    Ok(Year { opening, first: year == start, provisional, totals, shares, accounts })
}

fn year_of(date: &str) -> Result<u16> {
    Ok(date.parse::<Date>()?.year())
}

impl Ledger {
    pub fn books(&self, year: u16) -> Result<Books> {
        let y = load(&*self.repo, year)?;
        let closing = y.closing()?;
        let get = |from: &Balances, a: &Account| a.kind.sign() * from.get(&a.id).copied().unwrap_or(0);
        let balances: Vec<_> = y
            .accounts
            .iter()
            .map(|a| Balance { opening: get(&y.opening, a), amount: get(&closing, a), account: a.clone() })
            .filter(|b| b.opening != 0 || b.amount != 0)
            .collect();
        let profit = closing
            .iter()
            .filter(|(id, _)| y.accounts.iter().any(|a| a.id == **id && a.kind.in_profit()))
            .map(|(_, n)| -n)
            .sum();
        Ok(Books { balances, profit, provisional: y.provisional, auto: y.auto(year)? })
    }

    /// 総勘定元帳。自動の仕訳も含めて、日付の古い順に返す
    pub fn postings(&self, year: u16, account_id: i64) -> Result<Vec<Posting>> {
        let y = load(&*self.repo, year)?;
        let sign = y.accounts.iter().find(|a| a.id == account_id).ok_or(Error::UnknownAccount)?.kind.sign();
        // 年初の残高、人が入れた仕訳、年末の家事按分の順
        let (first, last): (Vec<_>, Vec<_>) =
            y.auto(year)?.into_iter().enumerate().partition(|(_, a)| a.kind != AutoKind::Share);
        let auto = |(i, a): (usize, AutoEntry)| (None, Some(i), a.date, String::new(), a.lines);
        let entries = self.repo.current(year)?.into_iter().map(|e| (Some(e.no), None, e.date, e.summary, e.lines));
        let mut balance = 0;
        let mut rows = vec![];
        for (no, kind, date, summary, lines) in
            first.into_iter().map(auto).chain(entries).chain(last.into_iter().map(auto))
        {
            let sum = |side| -> i64 {
                lines.iter().filter(|l| l.account_id == account_id && l.side == side).map(|l| l.amount).sum()
            };
            let (debit, credit) = (sum(Side::Debit), sum(Side::Credit));
            if debit == 0 && credit == 0 {
                continue;
            }
            balance += sign * (debit - credit);
            let own = if debit > 0 { Side::Debit } else { Side::Credit };
            let others = lines.iter().filter(|l| l.side != own).map(|l| l.account_name.clone()).collect();
            rows.push(Posting { no, auto: kind, date, summary, others, debit, credit, balance });
        }
        Ok(rows)
    }

    /// 締めている一番新しい年
    pub fn closed_through(&self) -> Result<Option<u16>> {
        self.repo.closed_through()
    }

    /// 使い始めの年。まだ何も入っていなければ `None`
    pub fn start_year(&self) -> Result<Option<u16>> {
        match self.repo.opening()?.filter(|e| e.action != Action::Delete) {
            Some(e) => Ok(Some(year_of(&e.date)?)),
            None => self.repo.first_year(),
        }
    }

    /// 次に締める年。何も入っていなければ `None`
    pub fn next_to_close(&self) -> Result<Option<u16>> {
        Ok(self.repo.closed_through()?.map(|y| y + 1).or(self.start_year()?))
    }

    /// 年を締める。残高を保存し、その年を直せなくする。古い年から順に締める
    pub fn close(&mut self, year: u16) -> Result<()> {
        self.start_year()?.filter(|s| *s <= year).ok_or(Error::NothingToClose(year))?;
        match self.next_to_close()? {
            Some(y) if y > year => return Err(Error::Closed(year)),
            Some(y) if y < year => return Err(Error::CloseFirst(y)),
            _ => {}
        }
        let next = load(&*self.repo, year)?.next()?;
        self.repo.close(year, &next)
    }

    /// 締めを外す。残高は後の年に続くので、それより後の年の締めも外し、外した年を返す
    pub fn reopen(&mut self, year: u16) -> Result<Vec<u16>> {
        if self.repo.closed_through()?.is_none_or(|y| y < year) {
            return Err(Error::NotClosed(year));
        }
        self.repo.reopen(year)
    }

    /// 前に締めたときから、翌年に移す残高がどう変わったか。一度も締めていなければ空
    pub fn closing_changes(&self, year: u16) -> Result<Vec<Change>> {
        let Some(old) = self.repo.last_closing(year)? else { return Ok(vec![]) };
        let y = load(&*self.repo, year)?;
        let new = y.next()?;
        let get = |from: &Balances, a: &Account| a.kind.sign() * from.get(&a.id).copied().unwrap_or(0);
        let change = |a: &Account| Change { before: get(&old, a), after: get(&new, a), account: a.clone() };
        Ok(y.accounts.iter().map(change).filter(|c| c.before != c.after).collect())
    }

    pub fn ratios(&self, year: u16) -> Result<Vec<Ratio>> {
        Ok(self.repo.ratios(year)?.into_iter().filter(|r| r.1 < 10_000).collect())
    }

    /// `percent` は仕事で使う割合。`35`、`33.3%` を読む。100なら按分しない
    pub fn set_ratio(&mut self, year: u16, account_id: i64, percent: &str) -> Result<()> {
        let account = self.repo.accounts()?.into_iter().find(|a| a.id == account_id).ok_or(Error::UnknownAccount)?;
        if account.kind != domain::Kind::Expense {
            return Err(Error::NotExpense);
        }
        self.repo.set_ratio(year, (account_id, parse_percent(percent)?))
    }

    pub fn opening(&self) -> Result<Opening> {
        let Some(e) = self.repo.opening()? else { return Ok(Opening::default()) };
        if e.action == Action::Delete {
            return Ok(Opening { rev: e.rev, ..Default::default() });
        }
        let capital = role_id(&self.repo.accounts()?, Role::Capital)?;
        let items = e.lines.iter().filter(|l| l.account_id != capital).map(|l| (l.account_id, l.amount.to_string()));
        Ok(Opening { rev: e.rev, year: year_of(&e.date)?, items: items.collect() })
    }

    /// 入力の途中の開始残高から計算した元入金。読めない金額があれば `None`
    pub fn opening_capital(&self, input: &Opening) -> Result<Option<i64>> {
        let accounts = self.repo.accounts()?;
        let mut sum = 0;
        for (id, text) in input.items.iter().filter(|i| !blank(&i.1)) {
            let Ok(amount) = parse_amount(text) else { return Ok(None) };
            let account = accounts.iter().find(|a| a.id == *id).ok_or(Error::UnknownAccount)?;
            sum += account.kind.sign() * amount.yen();
        }
        Ok(Some(sum))
    }

    /// 使い始めの残高を決める。元入金は差額から計算する。空欄と0円の科目は除く
    pub fn set_opening(&mut self, input: &Opening) -> Result<()> {
        let accounts = self.repo.accounts()?;
        let mut lines: Vec<Line> = vec![];
        for (id, text) in &input.items {
            if blank(text) {
                continue;
            }
            let account = accounts.iter().find(|a| a.id == *id).ok_or(Error::UnknownAccount)?;
            let side = match (account.kind, account.role) {
                (domain::Kind::Asset, None) => Side::Debit,
                (domain::Kind::Liability, None) => Side::Credit,
                _ => return Err(Error::NotOpening),
            };
            if lines.iter().any(|l| l.account_id == *id) {
                return Err(Error::SameAccount(account.name.clone()));
            }
            lines.push(Line { side, account_id: *id, amount: parse_amount(text)? });
        }
        let old = self.repo.opening()?;
        if old.as_ref().map_or(0, |e| e.rev) != input.rev {
            return Err(Error::Conflict);
        }
        let deleted = old.as_ref().is_some_and(|e| e.action == Action::Delete);
        let body = if lines.is_empty() {
            None
        } else {
            let net: i64 =
                lines.iter().map(|l| if l.side == Side::Debit { l.amount.yen() } else { -l.amount.yen() }).sum();
            if net != 0 {
                let side = if net > 0 { Side::Credit } else { Side::Debit };
                let account_id = role_id(&accounts, Role::Capital)?;
                lines.push(Line { side, account_id, amount: Amount::new(net.abs())? });
            }
            Some(EntryBody::new(Date::new(input.year, 1, 1)?, "開始残高", "", lines)?)
        };
        let action = match (&old, &body) {
            (None, None) => return Ok(()),
            (Some(_), None) if deleted => return Ok(()),
            (_, None) => Action::Delete,
            (None, _) => Action::Create,
            _ if deleted => Action::Restore,
            _ => Action::Update,
        };
        let target = old.map(|e| (e.no, e.rev));
        self.repo.append(NewRevision { opening: true, target, action, body, reason: None }).map(|_| ())
    }
}

fn blank(amount: &str) -> bool {
    matches!(half_width(amount).trim_end_matches('円'), "" | "0")
}

fn parse_percent(s: &str) -> Result<u16> {
    let s = half_width(s);
    let s = s.trim_end_matches('%').trim();
    let (whole, part) = s.split_once('.').unwrap_or((s, "0"));
    let digits = |t: &str, max: usize| !t.is_empty() && t.len() <= max && t.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole, 3) || !digits(part, 2) {
        return Err(Error::BadPercent);
    }
    let read = |t: &str| t.parse::<u16>().map_err(|_| Error::BadPercent);
    // 100以下を確かめてから掛ける
    let bp = u32::from(read(whole)?) * 100 + u32::from(read(&format!("{part:0<2}"))?);
    u16::try_from(bp).ok().filter(|n| *n <= 10_000).ok_or(Error::BadPercent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_percent() {
        for (s, bp) in [("35", 3500), ("35%", 3500), ("33.3", 3330), ("33.33%", 3333), ("０", 0), ("100", 10_000)] {
            assert_eq!(parse_percent(s).unwrap(), bp, "{s}");
        }
        for s in ["", "%", "101", "100.01", "-5", "3.333", "a", "1.", "999"] {
            assert!(parse_percent(s).is_err(), "{s}");
        }
    }
}
