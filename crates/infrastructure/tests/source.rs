//! 明細のファイルを読み、AIの答えから下書きを作るまでを確かめる
use application::{
    Ai, AiState, Date, EntryInput, Error, Heard, Ledger, LineInput, Message, Opening, Prompt, Purse, Result, Side,
    SourceContent, SourceFiles, SourceKind, SourceView,
};
use common::{Folder, later, nth};
use infrastructure::LocalFiles;
use std::sync::{Mutex, atomic::AtomicBool};

mod common;

/// 決めた返事をするAI。頼まれたことも覚えておく
struct Script {
    answer: &'static str,
    asked: Mutex<Vec<Prompt>>,
}

impl Ai for Script {
    fn name(&self) -> &'static str {
        "Claude"
    }
    fn check(&self) -> AiState {
        AiState::Ready
    }
    fn ask(&self, prompt: &Prompt, _: &AtomicBool, hear: &mut dyn FnMut(Heard)) -> Result<()> {
        self.asked.lock().unwrap().push(prompt.clone());
        hear(Heard::Message(Message::Answered(self.answer.into())));
        Ok(())
    }
}

fn ai(answer: &'static str) -> Script {
    Script { answer, asked: Mutex::default() }
}

fn today() -> Date {
    Date::new(2027, 12, 28).unwrap()
}

struct Desk {
    ledger: Ledger,
    dir: Folder,
}

const BANK: &str = "\
口座,1234567,,,
日付,内容,出金,入金,残高
2027/1/5,ﾄｳｷﾖｳﾃﾞﾝﾘﾖｸ 01,\"5,000\",,95000
2027/1/8,ｾﾌﾞﾝ 001,300,,94700
2027/1/20,ｶ)ヤマダ,,\"30,000\",124700
2027/2/5,ﾄｳｷﾖｳﾃﾞﾝﾘﾖｸ 02,\"5,200\",,119500
合計,,10500,30000,
";
const LAYOUT: &str = r#"```json
{"kind": "statement", "tables": [{"from": 2, "to": null, "label": null, "date": [0], "text": [1],
  "money": {"kind": "split", "out": 2, "in": 3}}]}
```"#;
const SORTED: &str = r#"{"items": [
    {"no": 1, "account": "水道光熱費", "summary": "電気代", "partner": "東京電力", "reason": "電力会社"},
    {"no": 2, "account": null, "summary": "セブン", "reason": "買ったものが不明"},
    {"no": 3, "account": "ない科目", "summary": "", "reason": ""}]}"#;

impl Desk {
    fn new(name: &str) -> Self {
        let dir = Folder::new(&format!("source-{name}"));
        Self { ledger: dir.ledger(), dir }
    }
    fn read(&mut self, name: &str, text: impl AsRef<[u8]>, ai: &dyn Ai) -> Result<Option<i64>> {
        self.read_in(2027, name, text, ai)
    }
    fn read_in(&mut self, year: u16, name: &str, text: impl AsRef<[u8]>, ai: &dyn Ai) -> Result<Option<i64>> {
        let path = self.dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        let Some(job) = self.ledger.start_reading(LocalFiles.open(&path)?, year, today())? else { return Ok(None) };
        let read = job.run(ai, &AtomicBool::new(false))?;
        self.ledger.save_read(&read).map(Some)
    }
    /// 口座を選んでいなければ、普通預金にする
    fn sort(&mut self, id: i64, ai: &dyn Ai) -> Result<i64> {
        if self.ledger.start_sorting(&[id], today()).err() == Some(Error::NoWallet) {
            let bank = self.ledger.accounts()?.into_iter().find(|a| a.name == "普通預金").unwrap().id;
            self.ledger.choose_wallet(id, bank)?;
        }
        let sorted = self.ledger.start_sorting(&[id], today())?.run(ai, &AtomicBool::new(false))?;
        self.ledger.save_sorted(&sorted)
    }
    fn first(&self) -> SourceView {
        self.ledger.sources(2027).unwrap().remove(0)
    }
}

#[test]
fn the_same_file_read_at_once_is_taken_once() {
    let mut d = Desk::new("twice");
    let path = d.dir.path().join("bank.csv");
    std::fs::write(&path, BANK).unwrap();
    let mut start = || d.ledger.start_reading(LocalFiles.open(&path).unwrap(), 2027, today()).unwrap().unwrap();
    let jobs = [start(), start()];
    let read = jobs.map(|job| job.run(&ai(LAYOUT), &AtomicBool::new(false)).unwrap());
    assert!(d.ledger.save_read(&read[0]).is_ok());
    assert_eq!(d.ledger.save_read(&read[1]), Err(Error::SameFile));
}

#[test]
fn a_statement_becomes_drafts() {
    let mut d = Desk::new("flow");
    let id = d.read("bank.csv", BANK, &ai(LAYOUT)).unwrap().unwrap();
    let s = d.first();
    assert_eq!((s.count, s.from.as_str(), s.to.as_str(), s.unread), (4, "2027-01-05", "2027-02-05", 0));
    assert_eq!(s.account_id, None);
    assert_eq!(d.ledger.start_sorting(&[id], today()).err(), Some(Error::NoWallet));
    assert_eq!(d.read("copy.csv", BANK, &ai(LAYOUT)), Err(Error::SameFile));

    let script = ai(SORTED);
    d.sort(id, &script).unwrap();
    let asked = script.asked.lock().unwrap().remove(0);
    assert!(asked.books.is_none() && asked.text.contains("1 | 出金 | 2件 | 5 | 5000〜5200円"), "{}", asked.text);
    let set = d.ledger.pending().unwrap().remove(0);
    assert_eq!((set.title.as_str(), set.created_by.as_str()), ("普通預金の明細 1/5〜2/5", "Claude"));
    let shown: Vec<_> = set
        .drafts
        .iter()
        .map(|x| (x.date(), x.name(), x.lines[0].account_name.clone(), x.lines[1].account_name.clone(), x.total()))
        .collect();
    let row = |date: &str, name: &str, debit: &str, credit: &str, yen| {
        (date.into(), name.into(), debit.into(), credit.into(), yen)
    };
    assert_eq!(
        shown,
        [
            row("2027-01-05", "電気代", "水道光熱費", "普通預金", 5000),
            row("2027-01-08", "セブン", "", "普通預金", 300),
            row("2027-01-20", "ｶ)ヤマダ", "普通預金", "", 30000),
            row("2027-02-05", "電気代", "水道光熱費", "普通預金", 5200),
        ]
    );
    let partner = |i: usize| set.drafts[i].draft.body.as_ref().unwrap().partner();
    assert_eq!((partner(0), partner(1), partner(3)), ("東京電力", "", "東京電力"));
    assert!(set.drafts[0].draft.reason.as_str().contains("ﾄｳｷﾖｳ") && set.drafts[0].draft.problem().is_none());
    assert!(d.ledger.sources(2027).unwrap().is_empty());
    assert_eq!(d.sort(id, &ai(SORTED)), Err(Error::SameFile));
    assert_eq!(d.ledger.remove_source(id), Err(Error::Conflict));
}

#[test]
fn approved_accounts_are_used_next_time() {
    let mut d = Desk::new("again");
    let id = d.read("a.csv", BANK, &ai(LAYOUT)).unwrap().unwrap();
    d.sort(id, &ai(SORTED)).unwrap();
    let set = d.ledger.pending().unwrap().remove(0);
    let power: Vec<_> = set.drafts.iter().filter(|x| x.name() == "電気代").map(|x| &x.draft).collect();
    d.ledger.approve(&power).unwrap();

    let next = "日付,内容,出金,入金\n2027/3/5,ﾄｳｷﾖｳﾃﾞﾝﾘﾖｸ 03,5100,\n";
    let id = d.read("b.csv", next, &ai(LAYOUT)).unwrap().unwrap();
    let script = ai("");
    d.sort(id, &script).unwrap();
    // 前と同じ相手だけなら、AIに聞かない
    assert!(script.asked.lock().unwrap().is_empty());
    let set = d.ledger.pending().unwrap().pop().unwrap();
    let power = &set.drafts[0];
    assert_eq!((power.name().as_str(), power.lines[0].account_name.as_str()), ("電気代", "水道光熱費"));
    assert_eq!(power.draft.body.as_ref().unwrap().partner(), "東京電力");
}

#[test]
fn a_rejected_file_can_be_sorted_again() {
    let mut d = Desk::new("reject");
    let id = d.read("a.csv", BANK, &ai(LAYOUT)).unwrap().unwrap();
    d.sort(id, &ai(SORTED)).unwrap();
    let ids: Vec<_> = d.ledger.pending().unwrap()[0].drafts.iter().map(|x| x.draft.id).collect();
    d.ledger.reject(&ids).unwrap();
    assert!(d.ledger.sources(2027).unwrap().is_empty());
    d.ledger.undo_reject(&ids).unwrap();
    assert_eq!(d.ledger.pending().unwrap()[0].drafts.len(), 4);
    d.ledger.reject(&ids).unwrap();
    assert_eq!(d.read("a.csv", BANK, &ai("")), Ok(None));
    assert_eq!(d.first().id, id);
    // 前の下書きが行を指しているので、消さずに元の状態へ戻す
    d.ledger.remove_source(id).unwrap();
    assert!(d.ledger.sources(2027).unwrap().is_empty());
    d.read("a.csv", BANK, &ai("")).unwrap();
    d.sort(id, &ai(SORTED)).unwrap();
    assert_eq!(d.ledger.pending().unwrap()[0].drafts.len(), 4);
    // 仕分け直したあとでは、前の下書きは戻せない
    assert_eq!(d.ledger.undo_reject(&ids), Err(Error::Conflict));
}

#[test]
fn bad_files_and_answers_change_nothing() {
    let mut d = Desk::new("bad");
    assert_eq!(d.read("a.csv", BANK, &ai("{}")), Err(Error::NotStatement));
    assert!(matches!(d.read("a.csv", BANK, &ai("分かりません")), Err(Error::Ai(_))));
    assert_eq!(d.read("a.csv", "名前,住所\na,b\n", &ai(LAYOUT)), Err(Error::NotStatement));
    assert!(matches!(LocalFiles.open(&d.dir.path().join("ない.csv")), Err(Error::File(_))));
    assert!(d.ledger.sources(2027).unwrap().is_empty());

    // 口座が分からなければ、選ぶまで仕分けない
    let no_wallet = r#"{"tables": [{"date": [0], "text": [1], "money": {"kind": "split", "out": 2, "in": 3}}]}"#;
    let id = d.read("a.csv", BANK, &ai(no_wallet)).unwrap().unwrap();
    assert_eq!(d.ledger.start_sorting(&[id], today()).err(), Some(Error::NoWallet));
    let find = |d: &Desk, name: &str| d.ledger.accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id;
    let (fee, card) = (find(&d, "通信費"), find(&d, "未払金"));
    assert_eq!(d.ledger.choose_wallet(id, fee), Err(Error::NotWallet));
    d.ledger.choose_wallet(id, card).unwrap();
    assert!(d.sort(id, &ai("だめ")).is_err());
    assert!(d.ledger.pending().unwrap().is_empty() && d.first().id == id);
    d.ledger.remove_source(id).unwrap();
    assert!(d.ledger.sources(2027).unwrap().is_empty());
}

/// 取り込むのは選んだ年の行だけ。ほかの年に切り替えて同じファイルを入れると、残りを取り込める
#[test]
fn a_file_across_years_is_taken_year_by_year() {
    let mut d = Desk::new("years");
    let accounts = d.ledger.accounts().unwrap();
    let id = |name: &str| accounts.iter().find(|a| a.name == name).unwrap().id;
    let line = |side, account_id| LineInput { side, account_id: Some(account_id), amount: "100".into() };
    let lines = vec![line(Side::Debit, id("消耗品費")), line(Side::Credit, id("普通預金"))];
    let old = EntryInput { date: "5/1".into(), summary: "見本".into(), partner: String::new(), lines };
    d.ledger.register(2026, &old).unwrap();

    let mixed = "日付,内容,出金,入金\n2026/12/28,ﾄｳｷﾖｳﾃﾞﾝﾘﾖｸ,5000,\n2027/1/8,ｾﾌﾞﾝ,300,\n2027/1/9,ｶ)ヤマダ,,900\n";
    assert_eq!(d.read_in(2025, "mix.csv", mixed, &ai(LAYOUT)), Err(Error::OtherYear(2027)));
    let file = d.read("mix.csv", mixed, &ai(LAYOUT)).unwrap().unwrap();
    let s = d.first();
    assert_eq!((s.count, s.total, s.from.as_str(), s.others.len()), (2, 1200, "2027-01-08", 1));
    assert_eq!((s.others[0].year, s.others[0].count), (2026, 1));
    assert!(d.ledger.sources(2026).unwrap().is_empty());
    assert_eq!(d.read_in(2026, "mix.csv", mixed, &ai("")), Err(Error::WaitingIn(2027)));
    let script = ai(SORTED);
    d.sort(file, &script).unwrap();
    assert!(!script.asked.lock().unwrap()[0].text.contains("ﾄｳｷﾖｳ"));
    let set = d.ledger.pending_in(2027).unwrap().remove(0);
    assert_eq!((set.title.as_str(), set.drafts.len()), ("普通預金の明細 1/8〜1/9", 2));
    assert!(d.ledger.pending_in(2026).unwrap().is_empty());
    assert_eq!(d.read("mix.csv", mixed, &ai("")), Err(Error::SameFile));

    // 締めた年には、取り込むことも、日付を直して移すこともできない
    d.ledger.close(2026, later()).unwrap();
    assert_eq!(d.read_in(2026, "mix.csv", mixed, &ai("")), Err(Error::Closed(2026)));
    let back = EntryInput { date: "2026/12/28".into(), ..old.clone() };
    assert_eq!(d.ledger.edit_draft(&set.drafts[0].draft, 2027, &back, &[], today()), Err(Error::Closed(2026)));
    let only = "日付,内容,出金,入金\n2026/12/5,ﾔﾁﾝ,100,\n";
    assert_eq!(d.read("old.csv", only, &ai(LAYOUT)), Err(Error::OtherYear(2026)));
    assert_eq!(d.read_in(2026, "old.csv", only, &ai(LAYOUT)), Err(Error::Closed(2026)));
    d.ledger.reopen(2026).unwrap();

    // 却下した行は戻さない
    d.ledger.reject(&[set.drafts[0].draft.id]).unwrap();
    assert_eq!(d.read_in(2026, "mix.csv", mixed, &ai("")), Ok(None));
    let s = d.ledger.sources(2026).unwrap().remove(0);
    assert_eq!((s.id, s.count, s.total, s.others.len(), s.from.as_str()), (file, 1, 5000, 0, "2026-12-28"));
    d.sort(file, &ai(SORTED)).unwrap();
    let left = d.ledger.pending_in(2026).unwrap().remove(0);
    assert_eq!((left.drafts.len(), left.drafts[0].date().as_str()), (1, "2026-12-28"));
    assert_eq!(d.read_in(2026, "mix.csv", mixed, &ai("")), Err(Error::SameFile));

    // 画面で切り替えられない年には移せない
    for date in ["2072/1/4", "1927/1/4"] {
        let lost = EntryInput { date: date.into(), ..old.clone() };
        let end = d.ledger.edit_draft(&left.drafts[0].draft, 2026, &lost, &[], today());
        assert!(matches!(end, Err(Error::DateOutOfReach(_, 2027))), "{end:?}");
    }

    // 日付を直すと、その年の承認待ちに移る
    let moved = EntryInput { date: "2027/1/4".into(), ..old };
    d.ledger.edit_draft(&left.drafts[0].draft, 2026, &moved, &[], today()).unwrap();
    assert!(d.ledger.pending_in(2026).unwrap().is_empty());
    assert_eq!(d.ledger.pending_in(2027).unwrap().iter().map(|s| s.drafts.len()).sum::<usize>(), 2);
}

/// 相手の名前だけでは分からない家賃などを、日にちと金額で見分けられるようにする
#[test]
fn regular_payments_are_shown_to_the_ai() {
    let mut d = Desk::new("regular");
    let id = |d: &Desk, name: &str| d.ledger.accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id;
    let line = |side, account_id| LineInput { side, account_id: Some(account_id), amount: "80000".into() };
    let lines = vec![line(Side::Debit, id(&d, "地代家賃")), line(Side::Credit, id(&d, "普通預金"))];
    for month in 10..=12 {
        let summary = format!("事務所家賃 {month}月分");
        let entry = EntryInput { date: format!("{month}/27"), summary, partner: "".into(), lines: lines.clone() };
        d.ledger.register(2026, &entry).unwrap();
    }
    let id = d.read("bank.csv", BANK, &ai(LAYOUT)).unwrap().unwrap();
    let script = ai(SORTED);
    d.sort(id, &script).unwrap();
    let asked = script.asked.lock().unwrap().remove(0);
    let shown = format!("{}\n{}", asked.guide, asked.text);
    assert!(shown.contains("\n事務所家賃: 地代家賃 / 普通預金、毎月、27日、80000円\n"), "{shown}");
}

#[test]
fn the_same_payment_is_not_added_twice() {
    let mut d = Desk::new("twin");
    let id = |d: &Desk, name: &str| d.ledger.accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id;
    // 手で入れた電気代。日付は2日違い、相手の科目も違う
    let line = |side, account_id| LineInput { side, account_id: Some(account_id), amount: "5000".into() };
    let lines = vec![line(Side::Debit, id(&d, "消耗品費")), line(Side::Credit, id(&d, "普通預金"))];
    let entry = EntryInput { date: "1/3".into(), summary: "電気代".into(), partner: "".into(), lines };
    d.ledger.register(2027, &entry).unwrap();
    let a = d.read("a.csv", BANK, &ai(LAYOUT)).unwrap().unwrap();
    d.sort(a, &ai(SORTED)).unwrap();
    let all = |d: &Desk| d.ledger.pending().unwrap().into_iter().flat_map(|s| s.drafts).collect::<Vec<_>>();
    let twins = |d: &Desk| all(d).iter().map(|x| x.draft.twin.is_some()).collect::<Vec<_>>();
    assert_eq!(twins(&d), [true, false, false, false]);
    let seen = all(&d);
    assert_eq!(
        (seen[0].draft.problem(), &seen[0].twin.as_ref().unwrap().date[..]),
        (Some(Error::Twin(nth(1))), "2027-01-03")
    );
    assert_eq!(d.ledger.approve(&[&seen[0].draft]), Err(Error::Twin(nth(1))));
    d.ledger.settle(&[&seen[0].draft]).unwrap();
    assert_eq!(d.ledger.settle(&[&seen[0].draft]), Err(Error::Conflict));
    let seen = all(&d);
    d.ledger.approve(&[&seen[0].draft, &seen[3].draft]).unwrap();

    // 期間が重なる別のファイル。同じ日の同じ金額が2つあるのは、同じファイルの中なら別の支払いとみなす
    let more =
        "日付,内容,出金,入金\n2027/2/5,ﾄｳｷﾖｳﾃﾞﾝﾘﾖｸ 02,5200,\n2027/3/5,ﾄｳｷﾖｳﾃﾞﾝﾘﾖｸ 03,700,\n2027/3/5,ﾄｳｷﾖｳﾃﾞﾝﾘﾖｸ 03,700,\n";
    let b = d.read("b.csv", more, &ai(LAYOUT)).unwrap().unwrap();
    d.sort(b, &ai("")).unwrap();
    assert_eq!(twins(&d), [false, false, true, false, false]);
    let seen = all(&d);
    d.ledger.approve(&[&seen[3].draft]).unwrap();
    assert_eq!(twins(&d), [false, false, true, false]);
    let seen = all(&d);
    d.ledger.approve(&[&seen[3].draft]).unwrap();
}

#[test]
fn receipts_are_sorted_together() {
    let mut d = Desk::new("receipt");
    let png = |shade: u8| {
        let mut out = std::io::Cursor::new(vec![]);
        image::RgbImage::from_pixel(2000, 1000, image::Rgb([shade; 3]))
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    };
    let one = ai(
        r#"{"receipts": [{"date": "2027-06-01", "total": 1080, "shop": "文具店", "items": "ペン", "paid": "card"}]}"#,
    );
    let two = ai(r#"{"receipts": [{"date": "2005-05-13", "total": 500, "shop": null, "items": null, "paid": null},
                         {"date": null, "total": null, "shop": "店", "items": null, "paid": "cash"}]}"#);
    let a = d.read("a.png", png(1), &one).unwrap().unwrap();
    let b = d.read("b.jpg", png(2), &two).unwrap().unwrap();
    let paper = one.asked.lock().unwrap()[0].paper.clone().unwrap();
    let size = image::load_from_memory(&paper.data).unwrap();
    assert_eq!((size.width(), size.height()), (1568, 784));
    assert_eq!(d.read("c.jpg", png(3), &ai(r#"{"receipts": []}"#)), Err(Error::NoReceipt));
    assert_eq!(d.read("d.heic", b"\0\0\0\x18ftypheic", &ai("")), Err(Error::BadPhoto));

    let shown: Vec<_> = d.ledger.sources(2027).unwrap().iter().map(|s| (s.count, s.total, s.from.clone())).collect();
    assert_eq!(shown, [(2, 500, String::new()), (1, 1080, "2027-06-01".into())]);
    let sorted = r#"{"items": [{"no": 1, "account": "消耗品費", "summary": "文房具", "reason": "ペン"}]}"#;
    let sorter = ai(sorted);
    let sorted = d.ledger.start_sorting(&[a, b], today()).unwrap().run(&sorter, &AtomicBool::new(false)).unwrap();
    assert!(sorter.asked.lock().unwrap()[0].text.contains("| 不明 | 店"));
    d.ledger.save_sorted(&sorted).unwrap();
    let set = d.ledger.pending().unwrap().remove(0);
    assert_eq!(set.title, "領収書 3枚");
    let shown: Vec<_> = set
        .drafts
        .iter()
        .map(|x| (x.name(), x.lines[0].account_name.as_str(), x.lines[1].account_name.as_str(), x.total()))
        .collect();
    let row = |name: &str, debit, credit, yen| (name.into(), debit, credit, yen);
    assert_eq!(
        shown,
        [
            row("文房具", "消耗品費", "未払金", 1080),
            row("領収書 (紙の日付は2005-05-13)", "", "事業主借", 500),
            row("店", "", "事業主借", 0),
        ]
    );
    assert!(set.drafts[0].paper.as_ref().unwrap().ends_with("a.png") && set.drafts[0].draft.problem().is_none());
    assert!(d.ledger.sources(2027).unwrap().is_empty());
}

/// 個人の口座の明細は、事業のものかどうかを全部ユーザーが決める。AIが科目を答えても使わない
#[test]
fn a_private_account_leaves_every_account_blank() {
    let mut d = Desk::new("private");
    // 前に承認した相手でも、科目は入れない
    let past = d.read("past.csv", BANK.replace("口座", "前の口座"), &ai(LAYOUT)).unwrap().unwrap();
    d.sort(past, &ai(SORTED)).unwrap();
    let set = d.ledger.pending().unwrap().remove(0);
    d.ledger.approve(&[&set.drafts[0].draft]).unwrap();
    d.ledger.reject(&set.drafts[1..].iter().map(|x| x.draft.id).collect::<Vec<_>>()).unwrap();
    let id = d.read("a.csv", BANK, &ai(LAYOUT)).unwrap().unwrap();
    let accounts = d.ledger.accounts().unwrap();
    let own = accounts.iter().find(|a| a.name == "事業主借").unwrap().id;
    d.ledger.choose_wallet(id, own).unwrap();
    let script = ai(r#"{"items": [
        {"no": 1, "account": "水道光熱費", "summary": "電気代"},
        {"no": 2, "account": "事業主貸", "summary": "セブン"},
        {"no": 3, "account": "売上", "summary": "ヤマダ"}]}"#);
    d.sort(id, &script).unwrap();
    let guide = script.asked.lock().unwrap().remove(0).guide;
    assert!(guide.contains("この明細の口座: 個人の口座") && guide.contains("account は全部 null"));
    // 指示文の科目の名前は、はじめからある科目の名前になる
    assert!(guide.contains("口座への振替は「事業主貸」"));
    assert!(!guide.contains("「{"));
    let set = d.ledger.pending().unwrap().remove(0);
    assert_eq!(set.title, "個人の口座の明細 1/5〜2/5");
    let shown: Vec<_> = set
        .drafts
        .iter()
        .map(|x| (x.name(), x.lines[0].account_name.as_str(), x.lines[1].account_name.as_str(), x.draft.problem()))
        .collect();
    assert_eq!(
        shown,
        [
            ("電気代".into(), "", "事業主借", Some(Error::NoAccount)),
            ("セブン".into(), "", "事業主借", Some(Error::NoAccount)),
            ("ヤマダ".into(), "事業主貸", "", Some(Error::NoAccount)),
            ("電気代".into(), "", "事業主借", Some(Error::NoAccount)),
        ]
    );
    let purses = [1, 2].map(|i| Purse::of(set.drafts[i].draft.body.as_ref().unwrap(), &accounts));
    assert_eq!(purses, [Purse::Own, Purse::Own]);
    // 個人のお金どうしにすると、承認できない
    let draw = accounts.iter().find(|a| a.name == "事業主貸").unwrap().id;
    d.ledger.choose_account(&[&set.drafts[1].draft], application::Spot { side: Side::Debit, nth: 0 }, draw).unwrap();
    let drafts = d.ledger.pending().unwrap().remove(0).drafts;
    assert_eq!(d.ledger.approve(&[&drafts[1].draft]), Err(Error::Private));
}

/// 通帳やカードの明細を、写真やPDFで入れる
#[test]
fn a_photo_of_a_statement_is_read_line_by_line() {
    let mut d = Desk::new("passbook");
    let png = |shade: u8| {
        let mut out = std::io::Cursor::new(vec![]);
        image::RgbImage::from_pixel(9, 9, image::Rgb([shade; 3])).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    };
    let book = ai(r#"{"statement": {"kind": "statement", "total": null, "rows": [
        {"date": "2027-01-05", "out": 5000, "in": null, "balance": 95000, "text": "デンキ"},
        {"date": "2027-01-20", "out": null, "in": 30000, "balance": 125000, "text": "ヤマダ"},
        {"date": null, "out": 100, "in": null, "balance": null, "text": "?"}]}}"#);
    let id = d.read("a.png", png(1), &book).unwrap().unwrap();
    let s = d.first();
    assert_eq!((s.kind, s.count, s.unread, s.doubt), (SourceKind::Statement, 2, 1, false));
    d.sort(id, &ai(SORTED)).unwrap();
    let set = d.ledger.pending().unwrap().remove(0);
    assert_eq!((set.title.as_str(), set.drafts.len()), ("普通預金の明細 1/5〜1/20", 2));
    assert!(set.drafts[0].paper.is_none());

    // 残高が合わない
    let wrong = ai(r#"{"statement": {"rows": [
        {"date": "2027-02-05", "out": 5000, "in": null, "balance": 95000, "text": "デンキ"},
        {"date": "2027-02-20", "out": 700, "in": null, "balance": 94000, "text": "ヤマダ"}]}}"#);
    d.read("b.png", png(2), &wrong).unwrap();
    assert!(d.first().doubt && d.first().account_id.is_none());
    assert_eq!(d.read("c.png", png(3), &ai(r#"{"statement": {"rows": []}}"#)), Err(Error::NotStatement));
}

/// 決められない払い方は、本人が選ぶまで空けておく
#[test]
fn an_unknown_way_to_pay_is_left_to_the_user() {
    let mut d = Desk::new("paid");
    let mut shade = 0;
    let mut wallet = |d: &mut Desk, answer| {
        shade += 1;
        let mut out = std::io::Cursor::new(vec![]);
        image::RgbImage::from_pixel(9, 9, image::Rgb([shade; 3])).write_to(&mut out, image::ImageFormat::Png).unwrap();
        d.read(&format!("{shade}.png"), out.into_inner(), &ai(answer)).unwrap();
        let id = d.first().account_id;
        d.ledger.accounts().unwrap().into_iter().find(|a| Some(a.id) == id).map(|a| a.name)
    };
    let debit =
        r#"{"receipts": [{"date": "2027-06-01", "total": 1850, "shop": "店", "items": null, "paid": "debit"}]}"#;
    assert_eq!(wallet(&mut d, debit), None);
    for (answer, want) in [
        (r#"{"receipts": [{"total": 10, "paid": "card"}]}"#, Some("未払金")),
        (r#"{"receipts": [{"total": 10, "paid": "emoney"}]}"#, Some("事業主借")),
        (r#"{"receipts": [{"total": 10, "paid": null}]}"#, Some("事業主借")),
        (r#"{"receipts": [{"total": 10, "paid": "other"}]}"#, None),
        (r#"{"receipts": [{"total": 10, "paid": "小切手"}]}"#, None),
        (r#"{"receipts": [{"total": 10, "paid": "card"}, {"total": 20, "paid": "cash"}]}"#, None),
    ] {
        assert_eq!(wallet(&mut d, answer).as_deref(), want, "{answer}");
    }
    let id = d.first().id;
    assert_eq!(d.ledger.start_sorting(&[id], today()).err(), Some(Error::NoWallet));

    // 普通預金から払った仕訳があれば、デビットは普通預金
    let b = d.read("b.csv", BANK, &ai(LAYOUT)).unwrap().unwrap();
    d.sort(b, &ai(SORTED)).unwrap();
    let set = d.ledger.pending().unwrap().remove(0);
    let ready: Vec<_> = set.drafts.iter().map(|x| &x.draft).filter(|x| x.problem().is_none()).collect();
    d.ledger.approve(&ready).unwrap();
    assert_eq!(wallet(&mut d, debit).as_deref(), Some("普通預金"));
}

/// 個人のお金で払ったことにした領収書と、カードの明細
#[test]
fn a_receipt_and_its_statement_are_twins() {
    let mut d = Desk::new("cross");
    let receipt =
        ai(r#"{"receipts": [{"date": "2027-01-06", "total": 5000, "shop": "見本電器", "items": null, "paid": null}]}"#);
    let png = |shade: u8| {
        let mut out = std::io::Cursor::new(vec![]);
        image::RgbImage::from_pixel(9, 9, image::Rgb([shade; 3])).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    };
    let sorted = r#"{"items": [{"no": 1, "account": "消耗品費", "summary": "見本", "reason": ""}]}"#;
    let a = d.read("a.png", png(1), &receipt).unwrap().unwrap();
    d.sort(a, &ai(sorted)).unwrap();
    let all = |d: &Desk| d.ledger.pending().unwrap().into_iter().flat_map(|s| s.drafts).collect::<Vec<_>>();
    d.ledger.approve(&[&all(&d)[0].draft]).unwrap();
    // 貸方は、領収書が事業主借、明細が普通預金
    let b = d.read("b.csv", BANK, &ai(LAYOUT)).unwrap().unwrap();
    d.sort(b, &ai(SORTED)).unwrap();
    let twins: Vec<_> = all(&d).iter().map(|x| x.draft.twin.is_some()).collect();
    assert_eq!(twins, [true, false, false, false]);
    // 別の領収書どうしは、同じ金額でも別の買い物とみなす。払ったところも違うとき
    let c = d.read("c.png", png(2), &receipt).unwrap().unwrap();
    let cash = d.ledger.accounts().unwrap().into_iter().find(|a| a.name == "現金").unwrap().id;
    d.ledger.choose_wallet(c, cash).unwrap();
    d.sort(c, &ai(sorted)).unwrap();
    assert!(all(&d).last().unwrap().draft.twin.is_none());
}

/// ガスと電気の料金と、使用量の表が、縦に並んだファイル
#[test]
fn bills_with_many_tables_are_read() {
    let mut d = Desk::new("bill");
    let mut text = String::from("# ガス\n番号,請求日,期間,料金,使用量\n");
    let month = |m: u8| format!("1,2026/{m}/20,{m}月分,{}", 4000 + u32::from(m));
    (1..=12).for_each(|m| text += &format!("{},24\n", month(m)));
    text +=
        "1,2027/1/20,1月分,5000,24\n\n# 電気\n番号,契約,請求日,期間,料金,使用量\n1,A,2027/1/20,12月分,9000,191.00\n";
    text += "\n# 日ごとの使用量\n番号,日,使用量\n1,2027/1/1,14\n1,2027/1/2,15\n1,2027/1/3,15\n";
    let tables = ai(r#"{"kind": "bill", "tables": [
        {"from": 2, "to": 15, "label": "ガス代", "date": [1], "text": [2], "money": {"kind": "spent", "column": 3}},
        {"from": 17, "to": 18, "label": "電気代", "date": [2], "text": [3], "money": {"kind": "spent", "column": 4}}]}"#);
    let bank = d.ledger.accounts().unwrap().into_iter().find(|a| a.name == "普通預金").unwrap().id;
    d.ledger.set_opening(&Opening { rev: None, year: 2027, items: vec![(Some(bank), "1000".into())] }).unwrap();
    let id = d.read("bill.csv", &text, &tables).unwrap().unwrap();
    let asked = &tables.asked.lock().unwrap()[0].text;
    assert!(asked.contains("17行目: [0]番号 [1]契約") && asked.contains("20行目: [0]番号 [1]日"), "{asked}");
    // 使い始める前の年は除く
    let s = d.first();
    assert_eq!((s.kind, s.count, s.old, s.total, s.text.as_str()), (SourceKind::Bill, 2, 12, 14000, "ガス代 1月分"));
    let sorted = r#"{"items": [{"no": 1, "account": "水道光熱費", "summary": "ガス代"}, {"no": 2, "account": "水道光熱費", "summary": "電気代"}]}"#;
    d.sort(id, &ai(sorted)).unwrap();
    let set = d.ledger.pending().unwrap().remove(0);
    assert_eq!(set.title, "ガス代・電気代");
    assert!(set.drafts[1].draft.reason.as_str().starts_with("料金「電気代"));
    let credit = |i: usize| set.drafts[i].lines[1].account_name.as_str();
    assert_eq!((credit(0), credit(1)), ("普通預金", "普通預金"));
}

/// Excelの行。`|` でつないで返す
fn sheet(name: &str) -> Vec<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files").join(name);
    let SourceContent::Rows(rows) = LocalFiles.open(&path).unwrap().content else { panic!("{name}") };
    rows.iter().map(|r| r.join("|")).collect()
}

#[test]
fn reads_every_shown_sheet_of_excel() {
    let expected = [
        "",
        "シート: 1月",
        "普通預金 1234567||||",
        "",
        "日付|内容|出金|入金|残高",
        "2027/1/5|トウキョウデンリョク|5000||95000",
        "2027/1/20|カ)ヤマダ||30000|",
        "",
        "シート: 2月",
        "日付|内容|出金|入金|残高",
        "2027/2/5 10:23|トウキョウデンリョク|5200||",
    ];
    assert_eq!(sheet("bank.xlsx"), expected);
    assert_eq!(sheet("card.xls"), ["利用日|利用先|金額", "2027/1/8|文具店|1980"]);
}

#[test]
fn excel_sheets_become_one_statement() {
    let mut d = Desk::new("excel");
    let script = ai(r#"{"kind": "statement", "tables": [
        {"from": 5, "to": 6, "date": [0], "text": [1], "money": {"kind": "split", "out": 2, "in": 3}},
        {"from": 10, "to": null, "date": [0], "text": [1], "money": {"kind": "split", "out": 2, "in": 3}}]}"#);
    d.read("bank.xlsx", include_bytes!("files/bank.xlsx"), &script).unwrap();
    let asked = script.asked.lock().unwrap().remove(0).text;
    assert!(asked.contains("9行目: [0]シート: 2月") && asked.contains("11行目: [0]2027/2/5 10:23"), "{asked}");
    let s = d.first();
    assert_eq!((s.count, s.from.as_str(), s.to.as_str(), s.unread), (3, "2027-01-05", "2027-02-05", 0));

    // 中身がExcelではない
    assert!(matches!(d.read("a.xlsx", b"PK\x03\x04word", &ai("")), Err(Error::File(_))));
}

/// 同じ領収書を2回撮って、一緒に入れたとき
#[test]
fn copies_of_a_receipt_are_asked_about() {
    let mut d = Desk::new("copies");
    let receipt = |date: &str, yen: u32| {
        format!(r#"{{"date": "{date}", "total": {yen}, "shop": "見本文具", "items": null, "paid": "card"}}"#)
    };
    let mut shade = 0;
    let mut photo = |d: &mut Desk, receipts: &[String]| {
        shade += 1;
        let mut out = std::io::Cursor::new(vec![]);
        image::RgbImage::from_pixel(9, 9, image::Rgb([shade; 3])).write_to(&mut out, image::ImageFormat::Png).unwrap();
        let answer = ai(String::leak(format!(r#"{{"receipts": [{}]}}"#, receipts.join(","))));
        let id = d.read(&format!("{shade}.png"), out.into_inner(), &answer).unwrap().unwrap();
        d.sort(id, &ai(r#"{"items": []}"#)).unwrap();
    };
    let last = |d: &Desk| d.ledger.pending().unwrap().pop().map(|s| s.drafts).unwrap_or_default();
    let copies = |d: &Desk| last(d).iter().map(|x| x.draft.copies.len()).collect::<Vec<_>>();
    let (same, other) = (receipt("2027-06-12", 1100), receipt("2027-06-13", 1100));
    let three = [same.clone(), other, same.clone(), same.clone()];
    let supplies = d.ledger.accounts().unwrap().into_iter().find(|a| a.name == "消耗品費").unwrap().id;
    let debit = application::Spot { side: Side::Debit, nth: 0 };

    // 1枚だけ入れる
    photo(&mut d, &three);
    assert_eq!(copies(&d), [2, 0, 2, 2]);
    let seen = last(&d);
    assert_eq!(seen[0].draft.problem(), Some(Error::SameReceipt(3)));
    assert_eq!(d.ledger.approve(&[&seen[0].draft]), Err(Error::SameReceipt(3)));
    d.ledger.keep_one(&seen[0].draft).unwrap();
    assert_eq!(copies(&d), [0, 0]);
    assert_eq!(last(&d)[0].draft.problem(), Some(Error::NoAccount));
    d.ledger.reject(&last(&d).iter().map(|x| x.draft.id).collect::<Vec<_>>()).unwrap();

    // 全部入れる。答えたあとは、片方を承認しても、もう片方をもう聞かない
    photo(&mut d, &three);
    d.ledger.keep_copies(&last(&d)[2].draft).unwrap();
    assert_eq!(copies(&d), [0, 0, 0, 0]);
    let seen = last(&d);
    d.ledger.choose_account(&seen.iter().map(|x| &x.draft).collect::<Vec<_>>(), debit, supplies).unwrap();
    let seen = last(&d);
    d.ledger.approve(&[&seen[0].draft]).unwrap();
    assert!(last(&d).iter().all(|x| x.draft.problem().is_none()));
    // 別のまとまりとは比べない。承認したものが、登録済みかもしれないものになる
    photo(&mut d, std::slice::from_ref(&same));
    assert_eq!((copies(&d), last(&d)[0].draft.twin), (vec![0], Some(nth(1))));
    d.ledger.reject(&[last(&d)[0].draft.id]).unwrap();
    d.ledger.reject(&last(&d).iter().map(|x| x.draft.id).collect::<Vec<_>>()).unwrap();
}

/// 日付の空いた領収書を、もう1枚を承認したあとに埋めて、同じものになったとき
#[test]
fn a_copy_filled_later_finds_the_approved_one() {
    let mut d = Desk::new("copies-later");
    let answer = ai(r#"{"receipts": [
        {"date": "2027-06-12", "total": 1100, "shop": "見本文具", "items": null, "paid": "card"},
        {"date": null, "total": 1100, "shop": "見本文具", "items": null, "paid": "card"}]}"#);
    let mut out = std::io::Cursor::new(vec![]);
    image::RgbImage::from_pixel(9, 9, image::Rgb([1; 3])).write_to(&mut out, image::ImageFormat::Png).unwrap();
    let id = d.read("a.png", out.into_inner(), &answer).unwrap().unwrap();
    d.sort(id, &ai(r#"{"items": [{"no": 1, "account": "消耗品費", "summary": "ペン", "reason": ""}]}"#)).unwrap();
    let all = |d: &Desk| d.ledger.pending().unwrap().remove(0).drafts;
    assert!(all(&d).iter().all(|x| x.draft.copies.is_empty()));
    d.ledger.approve(&[&all(&d)[0].draft]).unwrap();
    d.ledger.fill_date(&all(&d)[0].draft, 2027, "6/12", today()).unwrap();
    assert_eq!(all(&d)[0].draft.twin, Some(nth(1)));
}
