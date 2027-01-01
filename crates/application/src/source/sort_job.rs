use super::{DATA, ask};
use crate::{Account, AccountId, Ai, Error, Kind, Result, SourceKind, Standard};
use domain::{
    Happened, NewDraft, NewDraftSet, Partner, Reason, Sorting, Source, SourceGroup, Summary, Title, find_account,
    find_named, find_recurring, source_key, text::name_of,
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
    pub account_id: AccountId,
}

/// `{owner_draw}` のような所には、はじめからある科目の名前が入る
const GUIDE: &str = r#"個人事業主の青色申告の帳簿です。{what}。それぞれの科目と摘要と取引先を、JSONだけで答えてください。
{"items": [{"no": 1, "account": "科目", "summary": "摘要", "partner": "取引先", "reason": "理由"}]}
- 全部の no に答えます。
- account は、下の科目の一覧の名前をそのまま使います。過去の仕訳に同じ支払いがあれば、科目と摘要をそろえます。
- 相手の名前が会社名などで違っていても、中身が同じ支払いなら、過去の摘要を一字も変えずに使います。
- 相手の名前だけでは何のお金か分からないとき、「決まって来るもの」に、日にちと金額がほぼ同じで、相手の名前とも合うものが1つだけあれば、それと同じ支払いとみます。
{unsure}- 生活費の引き出しや、自分の個人の口座への振替は「{owner_draw}」、個人の口座からの振替は「{owner_loan}」です。預金の利息は「{owner_loan}」です。
- 国民年金、国民健康保険、所得税、住民税は「{owner_draw}」です。
{rule}- 家事按分は年末に自動で計算されるので、考えなくて構いません。
- summary は、何のお金かが分かる短い言葉。例: 電気代。店の名前しか分からなければ、読みやすくした店の名前。日付、番号、金額は入れません。
- partner は、お金を払ったか受け取った相手の、読みやすい名前。例: トウキヨウガス なら 東京ガス。過去の仕訳に同じ相手がいれば、その書き方にそろえます。支店や店の番号は入れません。書かれていなければ、推測せず null にします。
- reason は、そう考えた理由を20字くらいで。"#;

const UNSURE: &str = "- 何を買ったか分からない店(通販、コンビニ、スーパーなど)、飲食店、そのほか事業か私用か分からないものや、迷うものは、推測せず account を null にします。私用とは決めつけません。本人が選びます。\n";

const CARD: &str =
    "- 銀行の明細にあるカードの引き落としは、「{payable}」です。カードの利用は、カードの明細で経費にします。\n";

/// 個人の口座やカードでは、事業の支払いかどうかを本人が決める。AIは名前だけを読みやすくする
const OWN: &str = "- この明細は、本人の個人の口座かカードです。事業の支払いと私用の支払いが混ざっています。どちらかは本人が決めるので、account は全部 null にします。summary と partner だけを答えます。
";

const OWN_REASON: &str = "個人の口座かカードなので、科目は空けています";

const RECEIPT: &str = "- 事業の支払いとして出された領収書です。私用とは決めつけず、迷えば account を null にします。\n- 食事や食料品は、仕事の相手とのものか分からないので、account を null にします。\n- 領収書の summary は、買ったものを短く書きます。例: プリンターのインク、飲食代。何を買ったか分からなければ店の名前にします。店の名前は partner に書きます。\n";

/// AIに見せる、過去の仕訳の種類の数
const PAST: usize = 200;
/// AIに見せる、支払いのあった日にちの数
const DAYS: usize = 5;

/// 科目の決まった下書き
pub struct Sorted {
    pub(super) by: String,
    pub(super) set: NewDraftSet,
}

/// 科目を、AIに聞くところ。時間がかかるので、保存先とは切り離して動かせる
pub struct SortJob {
    pub(super) kind: SourceKind,
    pub(super) sources: Vec<Source>,
    pub(super) accounts: Vec<Account>,
    pub(super) past_items: Vec<PastItem>,
    pub(super) past: Vec<Happened>,
    /// 決まって来るものを探す年。仕分ける行の年か、今年の、古いほう
    pub(super) year: u16,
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
        let (before, own) = (self.before(), self.is_own());
        let known: Vec<_> = groups.iter().map(|g| before.get(&(g.key.clone(), g.items[0].out))).collect();
        let asking: Vec<_> = groups.iter().enumerate().filter(|(i, _)| known[*i].is_none()).collect();
        let mut answers: HashMap<usize, Line> = HashMap::new();
        if !asking.is_empty() {
            let answer: Answer = ask(ai, self.guide(), self.question(&asking), None, stop)?;
            answers.extend(answer.items.into_iter().map(|l| (l.no, l)));
        }
        let sortings = groups.iter().enumerate().map(|(i, g)| match known[i] {
            Some(past) => Ok(Sorting {
                account_id: (!own).then_some(past.account_id),
                summary: Summary::cut(&name_of(&past.summary)),
                partner: Partner::cut(&past.partner),
                reason: self.reason(g, if own { OWN_REASON } else { "前と同じ科目" })?,
            }),
            None => self.read(g, answers.get(&(i + 1))),
        });
        let mut sortings = sortings.collect::<Result<Vec<Sorting>>>()?;
        let mut drafts: Vec<NewDraft> = vec![];
        for source in &self.sources {
            let rest = sortings.split_off(source.groups().len());
            drafts.extend(source.drafts(&sortings, &self.accounts)?);
            sortings = rest;
        }
        Ok(Sorted { by: ai.name().into(), set: NewDraftSet::new(self.sources[0].year, self.title(&drafts)?, drafts)? })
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

    fn read(&self, group: &SourceGroup, line: Option<&Line>) -> Result<Sorting> {
        let account_id =
            line.and_then(|l| l.account.as_deref()).and_then(|name| find_named(&self.accounts, name)).map(|a| a.id);
        let own = self.is_own();
        let said = |f: fn(&Line) -> Option<&String>| line.and_then(f).map_or("", |s| s.as_str());
        let summary = Summary::cut(said(|l| l.summary.as_ref()));
        Ok(Sorting {
            account_id: account_id.filter(|_| !own),
            summary: summary.or_else(|| Summary::cut(&group.items[0].text)),
            partner: Partner::cut(said(|l| l.partner.as_ref())),
            reason: self.reason(group, if own { OWN_REASON } else { said(|l| l.reason.as_ref()) })?,
        })
    }

    fn guide(&self) -> String {
        let of = |kind| {
            let names: Vec<_> = self.accounts.iter().filter(|a| a.kind == kind).map(|a| a.name.as_str()).collect();
            names.join("、")
        };
        let (what, rule) = match self.kind {
            SourceKind::Statement => ("銀行かカードの明細を、相手ごとに1行にまとめて見せます", ""),
            SourceKind::Bill => ("電気やガスなどの料金の一覧を、種類ごとに1行にまとめて見せます", ""),
            SourceKind::Receipt => ("領収書の、店の名前と買ったものを見せます", RECEIPT),
        };
        let (unsure, rule) = match self.kind {
            _ if self.is_own() => ("", OWN.into()),
            _ => (UNSURE, format!("{CARD}{rule}")),
        };
        let mut guide = GUIDE.replace("{what}", what).replace("{unsure}", unsure).replace("{rule}", &rule);
        for s in Standard::ALL {
            guide = guide.replace(&format!("{{{}}}", s.code()), s.name());
        }
        let mut text = format!("{guide}\n- {DATA}\n\n科目\n");
        if let (SourceKind::Statement, [source]) = (self.kind, &self.sources[..]) {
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
        let names = |ids: &[AccountId]| ids.iter().map(|id| self.account_name(*id)).collect::<Vec<_>>().join("、");
        for h in &self.past {
            let partner = if h.partner.is_empty() { String::new() } else { format!("、{}", h.partner) };
            let line = format!("{}: {} / {}{partner}", name_of(&h.summary), names(&h.debits), names(&h.credits));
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

    /// 個人の口座やカードの明細か。領収書と料金の一覧は、事業のものとして渡されている
    fn is_own(&self) -> bool {
        if self.kind != SourceKind::Statement {
            return false;
        }
        let own = |id| find_account(&self.accounts, id).is_ok_and(|a| a.is(Standard::OwnerLoan));
        self.sources.iter().any(|s| s.account_id.is_some_and(own))
    }

    fn wallet_name(&self, source: &Source) -> &str {
        if self.is_own() { "個人の口座" } else { source.account_id.map_or("", |id| self.account_name(id)) }
    }

    fn account_name(&self, id: AccountId) -> &str {
        find_account(&self.accounts, id).map_or("(使っていない科目)", |a| a.name.as_str())
    }

    /// 「普通預金の明細 1/5〜12/28」か「ガス代・電気代」か「領収書 12枚」の形
    fn title(&self, drafts: &[NewDraft]) -> Result<Title> {
        let title = match (self.kind, &self.sources[..]) {
            (SourceKind::Statement, [source]) => {
                let wallet = self.wallet_name(source);
                let days = source
                    .period()
                    .map(|(from, to)| format!(" {}/{}〜{}/{}", from.month(), from.day(), to.month(), to.day()));
                format!("{wallet}の明細{}", days.unwrap_or_default())
            }
            (SourceKind::Bill, _) => {
                let mut names: Vec<&str> = vec![];
                for body in drafts.iter().filter_map(NewDraft::body) {
                    if !names.contains(&body.summary()) {
                        names.push(body.summary());
                    }
                }
                names.truncate(3);
                names.join("・")
            }
            _ => format!("領収書 {}枚", self.sources.iter().map(|s| s.items.len()).sum::<usize>()),
        };
        Title::cut(&title).ok_or(Error::EmptyTitle)
    }

    /// 承認するときに、もとの文章も読めるようにする
    fn reason(&self, group: &SourceGroup, why: &str) -> Result<Reason> {
        let text = &group.items[0].text;
        // 「利息 6月分」のように月ごとに違うものは、同じ理由になるように、月を出さない
        let same = group.items.iter().all(|i| i.text == *text);
        let text = if same && self.kind != SourceKind::Bill { text.clone() } else { name_of(text) };
        Reason::cut(&format!("{}「{text}」 {why}", self.what())).ok_or(Error::EmptyReason)
    }

    fn question(&self, groups: &[(usize, &SourceGroup)]) -> String {
        question(self.what(), groups)
    }

    fn what(&self) -> &'static str {
        match self.kind {
            SourceKind::Statement => "明細",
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
