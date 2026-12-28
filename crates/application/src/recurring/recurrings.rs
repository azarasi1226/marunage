use crate::{AccountRepository, Action, MonthState, PendingQueryService, Recurring, Result, Side, WatchRepository};
use domain::{Date, Happened, Month, find_recurring};

pub trait HappenedQueryService {
    /// `from` 年から `to` 年までの、今ある仕訳。使い始めの残高は含めない
    fn happened(&self, from: u16, to: u16) -> Result<Vec<Happened>>;
}

/// 1つの月。`date` はいつもの日
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthView {
    pub month: Month,
    pub state: MonthState,
    pub date: Date,
    /// 承認待ちの下書き
    pub draft: Option<i64>,
}

/// 決まって来るものと、その年の1月から12月
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurringView {
    pub item: Recurring,
    /// 「水道光熱費 / 普通預金」の形
    pub accounts: String,
    pub months: Vec<MonthView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recurrings {
    pub items: Vec<RecurringView>,
    /// 抜けのある項目の数。何か月抜けていても1つと数える
    pub missing: usize,
}

/// その年に決まって来るものと、抜けている月を、帳簿から見つける
pub fn recurrings(
    store: &(impl HappenedQueryService + PendingQueryService + AccountRepository + WatchRepository + ?Sized),
    year: u16,
    today: Date,
) -> Result<Recurrings> {
    let accounts = store.accounts()?;
    let names = |ids: &[i64]| {
        let name = |id: &i64| accounts.iter().find(|a| a.id == *id).map_or("", |a| a.name.as_str());
        ids.iter().map(name).collect::<Vec<_>>().join("、")
    };
    // 年1回のものは前の2年から見つける。12月の分が翌年にずれることもある
    let mut found = find_recurring(store.happened(year - 2, year + 1)?);
    found.sort_by_key(|r| (r.every, r.day));
    let waiting = waiting(store)?;
    let mut all = Recurrings::default();
    for item in found {
        let watch = store.watch(&item.key)?;
        let view = |n| {
            let month = Month::new(year, n)?;
            let mut state = item.state(month, today, &watch)?;
            let draft = waiting.iter().find(|(_, h)| item.month_of(h) == Some(month)).map(|(id, _)| *id);
            let draft = draft.filter(|_| state != MonthState::Came);
            if draft.is_some() {
                state = MonthState::Waiting;
            }
            Ok(MonthView { month, state, date: item.date(month)?, draft })
        };
        let months = (1..=12).map(view).collect::<Result<Vec<_>>>()?;
        if months.iter().any(|m| m.state != MonthState::Blank) {
            let accounts = format!("{} / {}", names(&item.key.debits), names(&item.key.credits));
            all.items.push(RecurringView { item, accounts, months });
        }
    }
    // 抜けのあるものを先に並べる
    let missing = |r: &RecurringView| r.months.iter().any(|m| m.state == MonthState::Missing);
    all.items.sort_by_key(|r| !missing(r));
    all.missing = all.items.iter().filter(|r| missing(r)).count();
    Ok(all)
}

/// 承認待ちの、追加の案。日付や科目が決まっていないものは数えない
fn waiting(query: &(impl PendingQueryService + ?Sized)) -> Result<Vec<(i64, Happened)>> {
    let read = |d: crate::Draft| {
        let body = d.body.filter(|_| d.action == Action::Create)?;
        let on = |side| body.lines.iter().filter(move |l| l.side == side).map(|l| l.account_id).collect();
        let (debits, credits) = (on(Side::Debit), on(Side::Credit));
        Some((
            d.id,
            Happened { date: body.date?, summary: body.summary, partner: body.partner, debits, credits, amount: 0 },
        ))
    };
    Ok(query.pending()?.into_iter().flat_map(|s| s.drafts).filter_map(|d| read(d.draft)).collect())
}
