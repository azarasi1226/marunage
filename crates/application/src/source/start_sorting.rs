use super::{PastItem, sort_job::SortJob};
use crate::{
    AccountRepository, ClosingRepository, Date, Error, HappenedQueryService, Result, SourceKind, SourceRepository,
};
use domain::Source;

pub trait PastItemsQueryService {
    /// 新しい順。消した仕訳と、科目が3つ以上の仕訳は含めない
    fn past_items(&self) -> Result<Vec<PastItem>>;
}

/// 取り込む年の行だけを仕分ける。明細は1つずつ、領収書は何枚でもまとめて、1つの依頼にする
pub fn start_sorting<S>(store: &S, ids: &[i64], today: Date) -> Result<SortJob>
where
    S: SourceRepository + AccountRepository + PastItemsQueryService + HappenedQueryService + ClosingRepository + ?Sized,
{
    let through = store.closed_through()?;
    let open = |id: &i64| {
        let mut source = store.find_source(*id)?;
        source.take_year(through)?;
        Ok(source)
    };
    let sources = ids.iter().map(open).collect::<Result<Vec<_>>>()?;
    let kind = sources.first().ok_or(Error::Empty)?.kind;
    sources.iter().try_for_each(|s| s.wallet().map(|_| ()))?;
    let years = || sources.iter().filter_map(Source::period).flat_map(|(from, to)| [from, to]).chain([today]);
    let (from, to) = (years().min().unwrap_or(today), years().max().unwrap_or(today));
    let mut past = store.happened(from.year() - 1, to.year())?;
    past.reverse();
    let mut accounts = store.accounts()?;
    accounts.retain(|a| (a.shown && !a.is_auto()) || sources.iter().any(|s| s.account_id == Some(a.id)));
    // 領収書は、同じ店でも買ったものが違うので、前の科目をそのまま使わない
    let past_items = if kind == SourceKind::Receipt { vec![] } else { store.past_items()? };
    Ok(SortJob { kind, sources, accounts, past_items, past, year: from.year() })
}
