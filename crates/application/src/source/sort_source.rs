use super::{DATA, ask};
use crate::{
    Account, AccountRepository, Ai, ClosingRepository, Date, DraftRepository, Error, HappenedQueryService, Kind,
    Result, Role, SourceKind, SourceRepository,
};
use domain::{
    Happened, NewDraft, NewDraftSet, Sorting, Source, SourceGroup, find_account, find_recurring, source_key,
    text::without_dates,
};
use serde::Deserialize;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fmt::Write,
    sync::atomic::AtomicBool,
};

/// 前に承認した、明細の1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastItem {
    pub text: String,
    pub out: bool,
    pub summary: String,
    pub partner: String,
    /// 口座の相手の科目
    pub account_id: i64,
}

pub trait PastItemsQueryService {
    /// 新しい順。消した仕訳と、科目が3つ以上の仕訳は含めない
    fn past_items(&self) -> Result<Vec<PastItem>>;
}

const GUIDE: &str = r#"個人事業主の青色申告の帳簿です。{what}。それぞれの科目と摘要と取引先を、JSONだけで答えてください。
{"items": [{"no": 1, "account": "科目", "summary": "摘要", "partner": "取引先", "reason": "理由"}]}
- 全部の no に答えます。
- account は、下の科目の一覧の名前をそのまま使います。過去の仕訳に同じ支払いがあれば、科目と摘要をそろえます。
- 相手の名前が会社名などで違っていても、中身が同じ支払いなら、過去の摘要を一字も変えずに使います。
- 相手の名前だけでは何のお金か分からないとき、「決まって来るもの」に、日にちと金額がほぼ同じで、相手の名前とも合うものが1つだけあれば、それと同じ支払いとみます。
{unsure}- 事業と関係ないことが明らかな出金は「事業主貸」、入金は「事業主借」です。預金の利息は「事業主借」です。
- 国民年金、国民健康保険、所得税、住民税は「事業主貸」です。
{rule}- 家事按分は年末に自動で計算されるので、考えなくて構いません。
- summary は、何のお金かが分かる短い言葉。例: 電気代。店の名前しか分からなければ、読みやすくした店の名前。日付、番号、金額は入れません。
- partner は、お金を払ったか受け取った相手の、読みやすい名前。例: トウキヨウガス なら 東京ガス。過去の仕訳に同じ相手がいれば、その書き方にそろえます。支店や店の番号は入れません。書かれていなければ、推測せず null にします。
- reason は、そう考えた理由を20字くらいで。"#;

const UNSURE: &str = "- 何を買ったか分からない店(通販、コンビニ、スーパーなど)や、迷うものは、推測せず account を null にします。本人が選びます。\n";

const CARD: &str =
    "- 銀行の明細にあるカードの引き落としは、「未払金」です。カードの利用は、カードの明細で経費にします。\n";

/// 個人の口座やカードの明細には、私用の支払いが混ざる
const OWN: &str = "- この明細は、本人の個人の口座かカードです。事業の支払いと私用の支払いが混ざっています。
- スーパー、コンビニ、外食、娯楽、病院、服、現金の引き出し、自分の口座への振替など、ふつうは私用のものは「事業主貸」にします。給料、還付、自分の口座からの振替など、事業の売上ではない入金は「事業主借」にします。
- 事業で使うことの多いもの(サーバー、ソフト、文具、家電、通販、交通、通信、電気、ガス、水道、家賃、駐車場、取引先らしい相手など)は、科目がはっきりすればその科目に、迷えば null にします。私用とは決めつけません。本人が選びます。
- カードの引き落としは、過去の仕訳でカードの支払いを「未払金」にしていれば「未払金」、していなければ「事業主貸」です。
- 取引先らしい相手からの入金は、過去の仕訳にそろえて「売上」か「売掛金」に、迷えば null にします。
";

const RECEIPT: &str = "- 食事や食料品は、仕事の相手とのものか分からないので、account を null にします。\n- 領収書の summary は、買ったものを短く書きます。例: プリンターのインク、飲食代。何を買ったか分からなければ店の名前にします。店の名前は partner に書きます。\n";

/// AIに見せる、過去の仕訳の種類の数
const PAST: usize = 200;
/// AIに見せる、支払いのあった日にちの数
const DAYS: usize = 5;

/// 科目を、AIに聞くところ。時間がかかるので、保存先とは切り離して動かせる
pub struct SortJob {
    kind: SourceKind,
    sources: Vec<Source>,
    accounts: Vec<Account>,
    past_items: Vec<PastItem>,
    past: Vec<Happened>,
    /// 仕分ける行の、いちばん古い年
    year: u16,
}

/// 科目の決まった下書き
pub struct Sorted {
    by: String,
    set: NewDraftSet,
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
    if sources.iter().any(|s| s.account_id == 0) {
        return Err(Error::NoWallet);
    }
    let years = || sources.iter().filter_map(Source::period).flat_map(|(from, to)| [from, to]).chain([today]);
    let (from, to) = (years().min().unwrap_or(today), years().max().unwrap_or(today));
    let mut past = store.happened(from.year() - 1, to.year())?;
    past.reverse();
    let mut accounts = store.accounts()?;
    accounts.retain(|a| (a.shown && !a.is_auto()) || sources.iter().any(|s| s.account_id == a.id));
    // 領収書は、同じ店でも買ったものが違うので、前の科目をそのまま使わない
    let past_items = if kind == SourceKind::Receipt { vec![] } else { store.past_items()? };
    Ok(SortJob { kind, sources, accounts, past_items, past, year: from.year() })
}

/// 下書きにする。全部できるか、何も変えないかのどちらか
pub fn save_sorted(drafts: &mut dyn DraftRepository, sorted: &Sorted) -> Result<i64> {
    drafts.add_drafts(&sorted.by, &sorted.set)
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
    partner: Option<String>,
    reason: Option<String>,
}

impl SortJob {
    /// 前と同じ相手は前の科目にし、残りだけをAIに聞く
    pub fn run(self, ai: &dyn Ai, stop: &AtomicBool) -> Result<Sorted> {
        let groups: Vec<_> = self.sources.iter().flat_map(Source::groups).collect();
        let before = self.before();
        let known: Vec<_> = groups.iter().map(|g| before.get(&(g.key.clone(), g.items[0].out))).collect();
        let asking: Vec<_> = groups.iter().enumerate().filter(|(i, _)| known[*i].is_none()).collect();
        let mut answers: HashMap<usize, Line> = HashMap::new();
        if !asking.is_empty() {
            let answer: Answer = ask(ai, self.guide(), self.question(&asking), None, stop)?;
            answers.extend(answer.items.into_iter().map(|l| (l.no, l)));
        }
        let sortings = groups.iter().enumerate().map(|(i, g)| match known[i] {
            Some(past) => Sorting {
                account_id: past.account_id,
                summary: name(&past.summary),
                partner: past.partner.clone(),
                reason: self.reason(g, "前と同じ科目"),
            },
            None => self.read(g, answers.get(&(i + 1))),
        });
        let mut sortings: Vec<Sorting> = sortings.collect();
        let mut drafts: Vec<NewDraft> = vec![];
        for source in &self.sources {
            let rest = sortings.split_off(source.groups().len());
            drafts.extend(source.drafts(&sortings, &self.accounts)?);
            sortings = rest;
        }
        Ok(Sorted { by: ai.name().into(), set: NewDraftSet::new(self.sources[0].year, &self.title(&drafts), drafts)? })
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
            partner: filled(line.and_then(|l| l.partner.as_ref())).unwrap_or_default(),
            reason: self.reason(group, &filled(line.and_then(|l| l.reason.as_ref())).unwrap_or_default()),
        }
    }

    fn guide(&self) -> String {
        let of = |kind| {
            let names: Vec<_> = self.accounts.iter().filter(|a| a.kind == kind).map(|a| a.name.as_str()).collect();
            names.join("、")
        };
        let (what, rule) = match self.kind {
            SourceKind::Csv => ("銀行かカードの明細を、相手ごとに1行にまとめて見せます", ""),
            SourceKind::Bill => ("電気やガスなどの料金の一覧を、種類ごとに1行にまとめて見せます", ""),
            SourceKind::Receipt => ("領収書の、店の名前と買ったものを見せます", RECEIPT),
        };
        let (unsure, rule) = match self.kind {
            SourceKind::Csv if self.is_own() => ("", OWN.into()),
            _ => (UNSURE, format!("{CARD}{rule}")),
        };
        let guide = GUIDE.replace("{what}", what).replace("{unsure}", unsure).replace("{rule}", &rule);
        let mut text = format!("{guide}\n- {DATA}\n\n科目\n");
        if let (SourceKind::Csv, [source]) = (self.kind, &self.sources[..]) {
            text = format!("{guide}\n- {DATA}\n\nこの明細の口座: {}\n\n科目\n", self.wallet_name(source));
        }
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
        text.push_str("\n過去の仕訳(摘要: 借方 / 貸方、取引先)\n");
        let mut seen = HashSet::new();
        let names = |ids: &[i64]| ids.iter().map(|id| self.account_name(*id)).collect::<Vec<_>>().join("、");
        for h in &self.past {
            let partner = if h.partner.is_empty() { String::new() } else { format!("、{}", h.partner) };
            let line = format!("{}: {} / {}{partner}", name(&h.summary), names(&h.debits), names(&h.credits));
            if seen.len() < PAST && seen.insert(line.clone()) {
                let _ = writeln!(text, "{line}");
            }
        }
        // 相手の名前だけでは分からない家賃などを、日にちと金額で見分ける。摘要がそろうと、抜け漏れでも同じものになる
        text.push_str("\n決まって来るもの(摘要: 借方 / 貸方、間隔、いつもの日、前回の金額)\n");
        for r in find_recurring(self.past.clone(), self.year) {
            let (debits, credits) = (names(&r.key.debits), names(&r.key.credits));
            let every = if r.every == 1 { "毎月".into() } else { format!("{}か月ごと", r.every) };
            let _ = writeln!(text, "{}: {debits} / {credits}、{every}、{}日、{}円", r.name, r.day, r.last.amount);
        }
        text
    }

    /// 個人の口座やカードの明細か
    fn is_own(&self) -> bool {
        let own = |a: &Account| a.role == Some(Role::OwnerLoan);
        self.sources.iter().any(|s| find_account(&self.accounts, s.account_id).is_ok_and(own))
    }

    fn wallet_name(&self, source: &Source) -> &str {
        if self.is_own() { "個人の口座" } else { self.account_name(source.account_id) }
    }

    fn account_name(&self, id: i64) -> &str {
        find_account(&self.accounts, id).map_or("(使っていない科目)", |a| a.name.as_str())
    }

    /// 「普通預金の明細 1/5〜12/28」か「ガス代・電気代」か「領収書 12枚」の形
    fn title(&self, drafts: &[NewDraft]) -> String {
        match (self.kind, &self.sources[..]) {
            (SourceKind::Csv, [source]) => {
                let wallet = self.wallet_name(source);
                let days = source.period().map(|(from, to)| {
                    let year =
                        |d: Date| if from.year() == to.year() { String::new() } else { format!("{}/", d.year()) };
                    format!(" {}{}/{}〜{}{}/{}", year(from), from.month(), from.day(), year(to), to.month(), to.day())
                });
                format!("{wallet}の明細{}", days.unwrap_or_default())
            }
            (SourceKind::Bill, _) => {
                let mut names: Vec<&str> = vec![];
                for body in drafts.iter().filter_map(NewDraft::body) {
                    if !names.contains(&body.summary.as_str()) {
                        names.push(&body.summary);
                    }
                }
                names.truncate(3);
                names.join("・")
            }
            _ => format!("領収書 {}枚", self.sources.iter().map(|s| s.items.len()).sum::<usize>()),
        }
    }

    /// 承認するときに、もとの文章も読めるようにする
    fn reason(&self, group: &SourceGroup, why: &str) -> String {
        let text = &group.items[0].text;
        // 料金の一覧は、使用期間が月ごとに違うので出さない
        let text = if self.kind == SourceKind::Bill { name(text) } else { text.clone() };
        format!("{}「{text}」 {why}", self.what()).trim_end().into()
    }

    fn question(&self, groups: &[(usize, &SourceGroup)]) -> String {
        question(self.what(), groups)
    }

    fn what(&self) -> &'static str {
        match self.kind {
            SourceKind::Csv => "明細",
            SourceKind::Bill => "料金",
            SourceKind::Receipt => "領収書",
        }
    }
}

fn question(what: &str, groups: &[(usize, &SourceGroup)]) -> String {
    let mut text = format!("no | 向き | 件数 | 日 | 金額 | {what}\n");
    for (i, g) in groups {
        let yen = || g.items.iter().filter_map(|i| i.amount).map(|a| a.yen());
        let amount = match (yen().min(), yen().max()) {
            (Some(min), Some(max)) if min == max => format!("{min}円"),
            (Some(min), Some(max)) => format!("{min}〜{max}円"),
            _ => "不明".into(),
        };
        let way = if g.items[0].out { "出金" } else { "入金" };
        let days: BTreeSet<u8> = g.items.iter().filter_map(|i| i.date).map(|d| d.day()).collect();
        let days: Vec<_> = days.iter().take(DAYS).map(u8::to_string).collect();
        let (days, count) = (days.join("、"), g.items.len());
        let _ = writeln!(text, "{} | {way} | {count}件 | {days} | {amount} | {}", i + 1, g.items[0].text);
    }
    text
}

/// 摘要から、日付の部分を除く
fn name(summary: &str) -> String {
    let name = without_dates(summary);
    if name.is_empty() { summary.into() } else { name }
}
