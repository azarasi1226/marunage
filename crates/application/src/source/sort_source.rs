use super::{DATA, ask};
use crate::{
    Account, AccountRepository, Ai, DraftRepository, Error, HappenedQueryService, Kind, Result, SourceRepository,
};
use domain::{Happened, Sorting, Source, SourceGroup, find_account, source_key, text::without_dates};
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
    sync::atomic::AtomicBool,
};

/// 前に承認した、明細の1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastItem {
    pub text: String,
    pub out: bool,
    pub summary: String,
    /// 口座の相手の科目
    pub account_id: i64,
}

pub trait PastItemsQueryService {
    /// 新しい順。消した仕訳と、科目が3つ以上の仕訳は含めない
    fn past_items(&self) -> Result<Vec<PastItem>>;
}

const GUIDE: &str = r#"個人事業主の青色申告の帳簿です。銀行かカードの明細を、相手ごとに1行にまとめて見せます。それぞれの科目と摘要を、JSONだけで答えてください。
{"items": [{"no": 1, "account": "科目", "summary": "摘要", "reason": "理由"}]}
- 全部の no に答えます。
- account は、下の科目の一覧の名前をそのまま使います。過去の仕訳に同じ支払いがあれば、科目と摘要をそろえます。
- 何を買ったか分からない店(通販、コンビニ、スーパーなど)や、迷うものは、推測せず account を null にします。本人が選びます。
- 事業と関係ないことが明らかな出金は「事業主貸」、入金は「事業主借」です。預金の利息は「事業主借」です。
- 国民年金、国民健康保険、所得税、住民税は「事業主貸」です。
- 銀行の明細にあるカードの引き落としは、「未払金」です。カードの利用は、カードの明細で経費にします。
- 家事按分は年末に自動で計算されるので、考えなくて構いません。
- summary は、何のお金かが分かる短い言葉。例: 電気代。店の名前しか分からなければ、読みやすくした店の名前。日付や番号は入れません。
- reason は、そう考えた理由を20字くらいで。"#;

/// AIに見せる、過去の仕訳の種類の数
const PAST: usize = 200;

/// 科目を、AIに聞くところ。時間がかかるので、保存先とは切り離して動かせる
pub struct SortJob {
    source: Source,
    accounts: Vec<Account>,
    past_items: Vec<PastItem>,
    past: Vec<Happened>,
}

/// 科目の決まった明細
pub struct Sorted {
    source: Source,
    title: String,
    by: String,
    sortings: Vec<Sorting>,
}

pub fn start_sorting<S>(store: &S, id: i64) -> Result<SortJob>
where
    S: SourceRepository + AccountRepository + PastItemsQueryService + HappenedQueryService + ?Sized,
{
    let source = store.find_source(id)?;
    let (from, to) = source.period().ok_or(Error::NotStatement)?;
    if source.account_id == 0 {
        return Err(Error::NoWallet);
    }
    let mut past = store.happened(from.year() - 1, to.year())?;
    past.reverse();
    let mut accounts = store.accounts()?;
    accounts.retain(|a| (a.shown && !a.is_auto()) || a.id == source.account_id);
    Ok(SortJob { source, accounts, past_items: store.past_items()?, past })
}

/// 下書きにする。全部できるか、何も変えないかのどちらか
pub fn save_sorted(drafts: &mut dyn DraftRepository, sorted: &Sorted) -> Result<i64> {
    drafts.add_drafts(&sorted.by, &sorted.source.drafts(&sorted.title, &sorted.sortings)?)
}

#[derive(Deserialize)]
struct Answer {
    items: Vec<Line>,
}

#[derive(Deserialize)]
struct Line {
    no: usize,
    account: Option<String>,
    summary: Option<String>,
    reason: Option<String>,
}

impl SortJob {
    /// 前と同じ相手は前の科目にし、残りだけをAIに聞く
    pub fn run(self, ai: &dyn Ai, stop: &AtomicBool) -> Result<Sorted> {
        let groups = self.source.groups();
        let before = self.before();
        let known: Vec<_> = groups.iter().map(|g| before.get(&(g.key.clone(), g.items[0].out))).collect();
        let asking: Vec<_> = groups.iter().enumerate().filter(|(i, _)| known[*i].is_none()).collect();
        let mut answers: HashMap<usize, Line> = HashMap::new();
        if !asking.is_empty() {
            let answer: Answer = ask(ai, self.guide(), question(&asking), stop)?;
            answers.extend(answer.items.into_iter().map(|l| (l.no, l)));
        }
        let sortings = groups.iter().enumerate().map(|(i, g)| match known[i] {
            Some(past) => {
                Sorting {
                    account_id: past.account_id, summary: name(&past.summary), reason: reason(g, "前と同じ科目")
                }
            }
            None => self.read(g, answers.get(&(i + 1))),
        });
        let sortings = sortings.collect();
        let title = self.title()?;
        Ok(Sorted { title, by: ai.name().into(), sortings, source: self.source })
    }

    /// 同じ相手をいつも同じ科目にしてきたものだけ
    fn before(&self) -> HashMap<(String, bool), &PastItem> {
        let (mut before, mut mixed) = (HashMap::<_, &PastItem>::new(), HashSet::new());
        for past in &self.past_items {
            let key = (source_key(&past.text), past.out);
            let first = before.entry(key.clone()).or_insert(past);
            if first.account_id != past.account_id || find_account(&self.accounts, past.account_id).is_err() {
                mixed.insert(key);
            }
        }
        before.retain(|key, _| !mixed.contains(key));
        before
    }

    fn read(&self, group: &SourceGroup, line: Option<&Line>) -> Sorting {
        let account = line.and_then(|l| l.account.as_deref());
        let account_id = self.accounts.iter().find(|a| account == Some(a.name.as_str())).map_or(0, |a| a.id);
        let filled = |s: Option<&String>| s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        Sorting {
            account_id,
            summary: filled(line.and_then(|l| l.summary.as_ref())).unwrap_or_else(|| group.items[0].text.clone()),
            reason: reason(group, &filled(line.and_then(|l| l.reason.as_ref())).unwrap_or_default()),
        }
    }

    fn guide(&self) -> String {
        let of = |kind| {
            let names: Vec<_> = self.accounts.iter().filter(|a| a.kind == kind).map(|a| a.name.as_str()).collect();
            names.join("、")
        };
        let wallet = self.account_name(self.source.account_id);
        let mut text = format!("{GUIDE}\n- {DATA}\n\nこの明細の口座: {wallet}\n\n科目\n");
        let kinds = [
            ("収益", Kind::Revenue),
            ("費用", Kind::Expense),
            ("資産", Kind::Asset),
            ("負債", Kind::Liability),
            ("資本", Kind::Equity),
        ];
        for (label, kind) in kinds {
            let _ = writeln!(text, "{label}: {}", of(kind));
        }
        text.push_str("\n過去の仕訳(摘要: 借方 / 貸方)\n");
        let mut seen = HashSet::new();
        for h in &self.past {
            let names = |ids: &[i64]| ids.iter().map(|id| self.account_name(*id)).collect::<Vec<_>>().join("、");
            let line = format!("{}: {} / {}", name(&h.summary), names(&h.debits), names(&h.credits));
            if seen.len() < PAST && seen.insert(line.clone()) {
                let _ = writeln!(text, "{line}");
            }
        }
        text
    }

    fn account_name(&self, id: i64) -> &str {
        find_account(&self.accounts, id).map_or("(使っていない科目)", |a| a.name.as_str())
    }

    /// 「普通預金の明細 1/5〜12/28」の形
    fn title(&self) -> Result<String> {
        let (from, to) = self.source.period().ok_or(Error::NotStatement)?;
        let wallet = self.account_name(self.source.account_id);
        Ok(format!("{wallet}の明細 {}/{}〜{}/{}", from.month(), from.day(), to.month(), to.day()))
    }
}

fn question(groups: &[(usize, &SourceGroup)]) -> String {
    let mut text = String::from("no | 向き | 件数 | 金額 | 明細\n");
    for (i, g) in groups {
        let yen = || g.items.iter().map(|i| i.amount.yen());
        let (min, max) = (yen().min().unwrap_or(0), yen().max().unwrap_or(0));
        let amount = if min == max { format!("{min}円") } else { format!("{min}〜{max}円") };
        let way = if g.items[0].out { "出金" } else { "入金" };
        let _ = writeln!(text, "{} | {way} | {}件 | {amount} | {}", i + 1, g.items.len(), g.items[0].text);
    }
    text
}

/// 摘要から、日付の部分を除く
fn name(summary: &str) -> String {
    let name = without_dates(summary);
    if name.is_empty() { summary.into() } else { name }
}

/// 承認するときに、明細の原文も読めるようにする
fn reason(group: &SourceGroup, why: &str) -> String {
    format!("明細「{}」 {why}", group.items[0].text).trim_end().into()
}
