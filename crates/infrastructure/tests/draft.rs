//! AIが案を出し、人が承認するまでを確かめる
use application::{
    AccountId, Action, Assistant, DraftInput, DraftView, EntryInput, Error, Ledger, LineInput, MonthState, Proposal,
    Side,
};
use common::{Folder, nth, rev};

mod common;

/// 人とAIが、同じ帳簿ファイルを別々に開いた状態
struct Desk {
    ledger: Ledger,
    ai: Assistant,
    dir: Folder,
}

impl Desk {
    fn new(name: &str) -> Self {
        let dir = Folder::new(&format!("draft-{name}"));
        Self { ledger: dir.ledger(), ai: Assistant::new(Box::new(dir.store()), "Claude"), dir }
    }
    fn entry(&self, summary: &str, debit: &str, credit: &str) -> EntryInput {
        let id = |name| self.ledger.accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id;
        EntryInput {
            date: "6/13".into(),
            summary: summary.into(),
            partner: "".into(),
            lines: vec![
                LineInput { side: Side::Debit, account_id: Some(id("水道光熱費")), amount: debit.into() },
                LineInput { side: Side::Credit, account_id: Some(id("普通預金")), amount: credit.into() },
            ],
        }
    }
    fn propose(&mut self, proposals: Vec<Proposal>) -> application::Result<i64> {
        let inputs: Vec<_> =
            proposals.into_iter().map(|proposal| DraftInput { proposal, reason: "明細から".into() }).collect();
        self.ai.propose(2027, "6月分", &inputs)
    }
    fn drafts(&self) -> Vec<DraftView> {
        self.ledger.pending().unwrap().into_iter().flat_map(|s| s.drafts).collect()
    }
    fn summaries(&self) -> Vec<String> {
        self.ledger.entries(2027).unwrap().into_iter().map(|e| e.summary).collect()
    }
}

/// 借方の1行め
const DEBIT: application::Spot = application::Spot { side: Side::Debit, nth: 0 };

#[test]
fn approve_create_update_delete() {
    let mut d = Desk::new("flow");
    let a = d.ledger.register(2027, &d.entry("電気代", "5000", "5000")).unwrap();
    let b = d.ledger.register(2027, &d.entry("二重", "5000", "5000")).unwrap();
    let (create, after) = (d.entry("ガス代", "3000", "3000"), d.entry("電気代 6月分", "5200", "5200"));
    d.propose(vec![
        Proposal::Create(create),
        Proposal::Update { no: a, rev: rev(1), after },
        Proposal::Delete { no: b, rev: rev(1) },
    ])
    .unwrap();

    // 承認するまで帳簿は変わらない
    assert_eq!(d.summaries(), ["電気代", "二重"]);
    let set = &d.ledger.pending().unwrap()[0];
    assert_eq!((set.title.as_str(), set.created_by.as_str()), ("6月分", "Claude"));
    let drafts = d.drafts();
    assert_eq!(
        drafts.iter().map(|x| x.draft.action).collect::<Vec<_>>(),
        [Action::Create, Action::Update, Action::Delete]
    );
    assert_eq!(drafts[1].before.as_ref().unwrap().total(), 5000);
    assert!(drafts.iter().all(|x| x.draft.problem().is_none()));

    let done = d.ledger.approve(&drafts.iter().map(|x| &x.draft).collect::<Vec<_>>()).unwrap();
    assert_eq!(done.iter().map(|r| r.no).collect::<Vec<_>>(), [nth(3), a, b]);
    assert_eq!(d.summaries(), ["電気代 6月分", "ガス代"]);
    assert_eq!(d.ledger.history(b).unwrap().len(), 2);
    assert!(d.ledger.pending().unwrap().is_empty());
    // 同じ案は2回承認できない
    assert!(matches!(d.ledger.approve(&[&drafts[0].draft]), Err(Error::Conflict)));
    assert_eq!(d.summaries().len(), 2);

    let db = rusqlite::Connection::open(d.dir.path().join("ledger.db")).unwrap();
    let origins: String = db
        .query_row(
            "SELECT group_concat(origin) FROM (SELECT origin FROM entry_revisions ORDER BY entry_no, rev)",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(origins, "human,ai,human,ai,ai");
}

#[test]
fn blank_amount_is_filled_before_approval() {
    let mut d = Desk::new("blank");
    let (blank, good) = (d.entry("ガス代", "", ""), d.entry("水道代", "2000", "2000"));
    d.propose(vec![Proposal::Create(blank), Proposal::Create(good)]).unwrap();
    let old = d.drafts();
    assert!(matches!(old[0].draft.problem(), Some(Error::BadAmount)));
    // 1件でもだめなら、ほかの1件も入らない
    assert!(d.ledger.approve(&[&old[1].draft, &old[0].draft]).is_err());
    assert!(d.summaries().is_empty());

    d.ledger
        .edit_draft(
            &old[0].draft,
            2027,
            &d.entry("ガス代", "3,000", "2,000"),
            &[],
            application::Date::new(2027, 7, 1).unwrap(),
        )
        .unwrap();
    assert!(d.drafts()[0].draft.problem().is_some());
    d.ledger
        .edit_draft(
            &d.drafts()[0].draft,
            2027,
            &d.entry("ガス代", "3,000", "3,000"),
            &[],
            application::Date::new(2027, 7, 1).unwrap(),
        )
        .unwrap();
    // 直す前の画面からは操作できない
    assert!(matches!(
        d.ledger.edit_draft(
            &old[0].draft,
            2027,
            &d.entry("x", "1", "1"),
            &[],
            application::Date::new(2027, 7, 1).unwrap()
        ),
        Err(Error::Conflict)
    ));
    let now = d.drafts();
    d.ledger.approve(&[&now[0].draft]).unwrap();
    assert_eq!(d.ledger.entries(2027).unwrap()[0].total(), 3000);

    // 残りを却下すると、もう承認できない
    d.ledger.reject(&[now[1].draft.id]).unwrap();
    assert!(matches!(d.ledger.approve(&[&now[1].draft]), Err(Error::Conflict)));
    assert!(matches!(d.ledger.reject(&[now[1].draft.id]), Err(Error::Conflict)));
    assert_eq!(d.summaries(), ["ガス代"]);
}

#[test]
fn drafts_are_rejected_when_their_entry_changes() {
    let mut d = Desk::new("stale");
    let no = d.ledger.register(2027, &d.entry("電気代", "5000", "5000")).unwrap();
    let extra = d.entry("ガス代", "1", "1");
    d.propose(vec![Proposal::Create(extra), Proposal::Delete { no, rev: rev(1) }]).unwrap();
    let seen = d.drafts();
    d.propose(vec![Proposal::Update { no, rev: rev(1), after: d.entry("電気代 6月", "5000", "5000") }]).unwrap();
    // 自分で直すと、その仕訳への下書きだけが、どのまとまりでも却下される
    assert_eq!(d.ledger.revise(no, rev(1), 2027, &d.entry("電気代", "5100", "5100"), ""), Ok(2));
    assert_eq!(d.drafts(), seen[..1]);
    // 古い画面のまま承認しても止まり、いっしょに選んだ追加も入らない
    assert!(matches!(d.ledger.approve(&[&seen[0].draft, &seen[1].draft]), Err(Error::Conflict)));
    assert_eq!(d.summaries(), ["電気代"]);
    assert_eq!(d.drafts().len(), 1);

    // 消したとき。戻しても、却下した下書きは戻らない
    d.propose(vec![Proposal::Delete { no, rev: rev(2) }]).unwrap();
    assert_eq!(d.ledger.remove(no, rev(2), ""), Ok(1));
    d.ledger.restore(no).unwrap();
    assert_eq!(d.drafts().len(), 1);

    // ほかのまとまりの下書きを承認したとき
    let after = d.entry("電気代 6月", "5000", "5000");
    for proposal in [Proposal::Update { no, rev: rev(4), after }, Proposal::Delete { no, rev: rev(4) }] {
        d.propose(vec![proposal]).unwrap();
    }
    let seen = d.drafts();
    assert_eq!(d.ledger.approve(&[&seen[1].draft, &seen[2].draft]).map(|_| ()), Err(Error::SameEntry(no)));
    assert_eq!(d.ledger.approve(&[&seen[1].draft]).unwrap(), [application::Recorded { no, rejected: 1 }]);
    assert_eq!((d.drafts().len(), d.summaries()), (1, vec!["電気代 6月".to_owned()]));
}

#[test]
fn a_rejection_can_be_undone() {
    let mut d = Desk::new("undo-reject");
    let no = d.ledger.register(2027, &d.entry("電気代", "5000", "5000")).unwrap();
    let extra = d.entry("ガス代", "1", "1");
    d.propose(vec![Proposal::Create(extra), Proposal::Delete { no, rev: rev(1) }]).unwrap();
    let seen = d.drafts();
    let ids: Vec<_> = seen.iter().map(|x| x.draft.id).collect();
    d.ledger.reject(&ids).unwrap();
    assert!(d.drafts().is_empty());
    // 中身も並びも、却下する前のまま戻る
    d.ledger.undo_reject(&ids).unwrap();
    assert_eq!(d.drafts(), seen);
    assert_eq!(d.ledger.undo_reject(&ids), Err(Error::Conflict));

    // 元の仕訳が先に変わっていれば、いっしょに却下したものも戻さない
    d.ledger.reject(&ids).unwrap();
    d.ledger.revise(no, rev(1), 2027, &d.entry("電気代", "5100", "5100"), "").unwrap();
    assert_eq!(d.ledger.undo_reject(&ids), Err(Error::Conflict));
    assert!(d.drafts().is_empty());
    d.ledger.undo_reject(&ids[..1]).unwrap();
    assert_eq!(d.drafts(), seen[..1]);
}

#[test]
fn refuses_bad_proposals() {
    let mut d = Desk::new("bad");
    let no = d.ledger.register(2027, &d.entry("電気代", "5000", "5000")).unwrap();
    let good = d.entry("ガス代", "1", "1");
    let mut unknown = good.clone();
    unknown.lines[0].account_id = AccountId::new(9999);

    assert!(matches!(d.propose(vec![]), Err(Error::Empty)));
    assert!(matches!(d.ai.propose(2027, " ", &[]), Err(Error::EmptyTitle)));
    let no_reason = DraftInput { proposal: Proposal::Create(good.clone()), reason: " ".into() };
    assert!(matches!(d.ai.propose(2027, "6月分", &[no_reason]), Err(Error::EmptyReason)));
    let mut long = good.clone();
    long.partner = "あ".repeat(101);
    assert!(matches!(d.propose(vec![Proposal::Create(long)]), Err(Error::TooLong("取引先", 100))));
    // 良い案といっしょでも、全部を断る
    let with = |p| vec![Proposal::Create(good.clone()), p];
    assert!(matches!(d.propose(with(Proposal::Create(unknown))), Err(Error::UnknownAccount)));
    assert!(matches!(d.propose(with(Proposal::Delete { no: nth(99), rev: rev(1) })), Err(Error::NotFound)));
    assert!(matches!(d.propose(with(Proposal::Delete { no, rev: rev(2) })), Err(Error::Conflict)));
    let bad_amount = d.entry("ガス代", "abc", "1");
    assert!(matches!(d.propose(with(Proposal::Create(bad_amount))), Err(Error::BadAmount)));
    assert!(d.ledger.pending().unwrap().is_empty());

    // 同じ仕訳への案は、1つにまとめさせる
    let both = vec![Proposal::Delete { no, rev: rev(1) }, Proposal::Update { no, rev: rev(1), after: good.clone() }];
    assert_eq!(d.propose(both), Err(Error::SameEntry(no)));

    // 何に使ったかは空いていてよいが、何で払ったかが空なら、聞かせる
    let accounts = d.ledger.accounts().unwrap();
    let with = |debit: &str, credit: &str| {
        let id = |name: &str| accounts.iter().find(|a| a.name == name).map(|a| a.id);
        let mut input = good.clone();
        (input.lines[0].account_id, input.lines[1].account_id) = (id(debit), id(credit));
        vec![Proposal::Create(input)]
    };
    let no_way = [("", ""), ("消耗品費", ""), ("", "売上"), ("", "売掛金"), ("買掛金", "")].map(|(a, b)| with(a, b));
    let fine =
        [("", "現金"), ("普通預金", ""), ("", "事業主借"), ("売掛金", ""), ("", "買掛金")].map(|(a, b)| with(a, b));
    for p in no_way {
        assert_eq!(d.propose(p), Err(Error::NoPayment));
    }
    for p in fine {
        d.propose(p).unwrap();
    }
    // 出した下書きを、あとから空にすることもできない
    let Proposal::Create(blank) = with("消耗品費", "").remove(0) else { unreachable!() };
    let seen = d.drafts().remove(0);
    assert_eq!(d.ai.edit_draft(&seen, 2027, &blank), Err(Error::NoPayment));
}

#[test]
fn unknown_accounts_are_chosen_together() {
    let mut d = Desk::new("choose");
    let mut unknown = d.entry("オンラインストア", "1850", "1850");
    unknown.lines[0].account_id = None;
    let list = ["6/1", "6/2", "6/3"].map(|date| Proposal::Create(EntryInput { date: date.into(), ..unknown.clone() }));
    let set = d.propose(list.to_vec()).unwrap();
    let before = d.ledger.outside_changes().unwrap();
    d.ai.pending().unwrap();
    assert_eq!(d.ledger.outside_changes().unwrap(), before);
    let old = d.drafts();
    assert!(old.iter().all(|x| x.draft.problem() == Some(Error::NoAccount)));
    let accounts = d.ledger.accounts().unwrap();
    let id = |name: &str| accounts.iter().find(|a| a.name == name).unwrap().id;
    let supplies = id("消耗品費");
    d.ledger.choose_account(&[&old[0].draft, &old[1].draft], DEBIT, supplies).unwrap();
    d.ledger.choose_account(&[&old[2].draft], DEBIT, id("事業主貸")).unwrap();
    let now = d.drafts();
    let names: Vec<_> = now.iter().map(|x| x.lines[0].account_name.as_str()).collect();
    assert_eq!(names, ["消耗品費", "消耗品費", "事業主貸"]);
    // 1件でも古ければ、どれも変えない
    assert_eq!(d.ledger.choose_account(&[&now[0].draft, &old[1].draft], DEBIT, supplies), Err(Error::Conflict));

    // 1件を直し、ほかは科目だけをそろえる
    let input = EntryInput { date: "6/9".into(), ..d.entry("文房具", "900", "900") };
    d.ledger
        .edit_draft(&now[0].draft, 2027, &input, &[&now[1].draft], application::Date::new(2027, 7, 1).unwrap())
        .unwrap();
    let now = d.drafts();
    let shown: Vec<_> = now.iter().map(|x| (x.name(), x.date(), x.total(), x.lines[0].account_name.clone())).collect();
    let row = |name: &str, date: &str, total, account: &str| (name.into(), date.into(), total, account.into());
    assert_eq!(shown[0], row("文房具", "2027-06-09", 900, "水道光熱費"));
    assert_eq!(shown[1], row("オンラインストア", "2027-06-02", 1850, "水道光熱費"));

    d.ledger.rename_drafts(set, " 買い物 ").unwrap();
    assert_eq!(d.ledger.rename_drafts(set, " "), Err(Error::EmptyTitle));
    assert_eq!(d.ledger.pending().unwrap()[0].title, "買い物");
    // AIが案を出すと、画面から分かる
    d.propose(vec![Proposal::Create(d.entry("ガス代", "", ""))]).unwrap();
    assert_ne!(d.ledger.outside_changes().unwrap(), before);
    d.ledger.fill_amount(&d.drafts()[3].draft, None, "3,200").unwrap();
    assert_eq!(d.drafts()[3].draft.problem(), None);
}

#[test]
fn a_missing_date_is_filled_on_the_card() {
    let mut d = Desk::new("fill-date");
    d.propose(vec![Proposal::Create(EntryInput { date: "".into(), ..d.entry("ガス代", "900", "900") })]).unwrap();
    let seen = d.drafts()[0].draft.clone();
    assert_eq!(seen.problem(), Some(Error::BadDate));
    let today = application::Date::new(2027, 7, 1).unwrap();
    assert_eq!(d.ledger.fill_date(&seen, 2027, "6/31", today), Err(Error::BadDate));
    assert!(matches!(d.ledger.fill_date(&seen, 2027, "1990/6/3", today), Err(Error::DateOutOfReach(..))));
    d.ledger.fill_date(&seen, 2027, "6/3", today).unwrap();
    assert_eq!((d.drafts()[0].date().as_str(), d.drafts()[0].draft.problem()), ("2027-06-03", None));
}

#[test]
fn the_rest_is_filled_on_the_card() {
    let mut d = Desk::new("fill-rest");
    let mut blank = EntryInput { summary: "".into(), ..d.entry("", "900", "900") };
    d.propose(vec![Proposal::Create(blank.clone())]).unwrap();
    let seen = d.drafts()[0].draft.clone();
    assert_eq!(seen.problem(), Some(Error::EmptySummary));
    assert_eq!(d.ledger.fill_summary(&seen, " "), Err(Error::EmptySummary));
    d.ledger.fill_summary(&seen, "ガス代").unwrap();
    assert_eq!((d.drafts()[0].name().as_str(), d.drafts()[0].draft.problem()), ("ガス代", None));

    // 科目が3つのときは、空いた行だけに入る。金額は、空いていない側の合計を出す
    blank.summary = "備品".into();
    blank.lines.insert(1, LineInput { amount: "".into(), ..blank.lines[0].clone() });
    blank.lines[0].amount = "800".into();
    d.propose(vec![Proposal::Create(blank.clone())]).unwrap();
    let seen = d.drafts()[1].clone();
    assert_eq!((seen.total(), seen.draft.problem()), (900, Some(Error::BadAmount)));
    d.ledger.fill_amount(&seen.draft, Some(application::Spot { nth: 1, ..DEBIT }), "100").unwrap();
    assert_eq!(d.drafts()[1].draft.problem(), None);

    // 借方と貸方が同じ科目の案は受け取らない
    blank.lines[0].account_id = blank.lines[2].account_id;
    assert_eq!(d.propose(vec![Proposal::Create(blank)]), Err(Error::SameSides));
}

#[test]
fn waiting_drafts_are_not_missing() {
    let mut d = Desk::new("waiting");
    for month in 1..=3 {
        let entry = EntryInput { date: format!("{month}/13"), ..d.entry("電気代", "5000", "5000") };
        d.ledger.register(2027, &entry).unwrap();
    }
    let may = EntryInput { date: "5/14".into(), ..d.entry("電気代 5月分", "", "") };
    d.propose(vec![Proposal::Create(may)]).unwrap();
    let all = d.ledger.recurrings(2027, application::Date::new(2027, 7, 1).unwrap()).unwrap();
    let months = &all.items[0].months;
    assert_eq!((months[3].state, months[4].state), (MonthState::Missing, MonthState::Waiting));
    assert_eq!((months[4].draft, all.missing), (Some(d.drafts()[0].draft.id), 1));
}

/// 「別の支払い」と答えた仕訳とだけ比べず、ほかの仕訳とは比べ続ける
#[test]
fn only_the_shown_entries_are_set_apart() {
    let mut d = Desk::new("apart");
    let today = application::Date::new(2027, 7, 1).unwrap();
    let on =
        |d: &Desk, date: &str, summary: &str, yen: &str| EntryInput { date: date.into(), ..d.entry(summary, yen, yen) };
    for (date, summary, yen) in [("6/12", "インク", "5000"), ("6/14", "駐車場", "3000"), ("6/11", "切手", "3000")]
    {
        d.ledger.register(2027, &on(&d, date, summary, yen)).unwrap();
    }
    let twins = |d: &Desk| d.drafts()[0].twins.iter().map(|t| t.summary.clone()).collect::<Vec<_>>();
    d.propose(vec![Proposal::Create(on(&d, "6/13", "インク", "3000"))]).unwrap();
    // 合うものは全部、日付の順に出す
    assert_eq!(twins(&d), ["切手", "駐車場"]);
    d.ledger.settle(&[&d.drafts()[0].draft]).unwrap();
    assert!(twins(&d).is_empty());

    // 金額を直したら、答えていない仕訳と比べ直す
    let edit = |d: &mut Desk, yen: &str| {
        let (seen, input) = (d.drafts().remove(0).draft, on(d, "6/13", "インク", yen));
        d.ledger.edit_draft(&seen, 2027, &input, &[], today).unwrap();
    };
    edit(&mut d, "5000");
    assert_eq!(twins(&d), ["インク"]);
    // 戻しても、前に答えたものは聞き直さない。摘要を直しただけのときも同じ
    edit(&mut d, "3000");
    assert!(twins(&d).is_empty());
    // あとから帳簿に入った仕訳とは比べる。画面に出ていなかったものがあれば、答えを受け取らない
    d.ledger.register(2027, &on(&d, "6/13", "封筒", "3000")).unwrap();
    let seen = d.drafts().remove(0).draft;
    d.ledger.register(2027, &on(&d, "6/13", "ガス代", "3000")).unwrap();
    assert_eq!(d.ledger.settle(&[&seen]), Err(Error::Conflict));
    assert_eq!(twins(&d), ["封筒", "ガス代"]);
    d.ledger.settle(&[&d.drafts()[0].draft]).unwrap();
    d.ledger.approve(&[&d.drafts()[0].draft]).unwrap();

    // 承認したあとのミスチェックも、答えた仕訳とだけ組にしない
    let doubles = |d: &Desk| d.ledger.mistakes(2027).unwrap().doubles;
    let names = |d: &Desk| doubles(d).iter().map(|x| x.double.entries.len()).collect::<Vec<_>>();
    assert_eq!(names(&d), [2]);
    d.ledger.register(2027, &on(&d, "6/13", "インク", "3000")).unwrap();
    assert_eq!(names(&d), [4]);
}
