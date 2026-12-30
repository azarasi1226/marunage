//! チャットの保存と、出した下書きとのつながり
use application::{Assistant, Date, DraftInput, EntryInput, Error, Filter, Ledger, LineInput, Message, Proposal, Side};
use common::{Folder, rev};

mod common;

#[test]
fn chats_are_kept_with_their_drafts() {
    let dir = Folder::new("chat");
    let mut l = dir.ledger();
    let mut ai = Assistant::new(Box::new(dir.store()), "Claude");
    let today = Date::new(2027, 12, 1).unwrap();

    assert_eq!(l.ask_ai(None, " ", 2027, today).unwrap_err(), Error::NothingAsked);
    assert!(l.chats(2027).unwrap().is_empty());
    let (id, prompt) = l.ask_ai(None, "ガス代を入れて", 2027, today).unwrap();
    assert!(prompt.guide.contains("2027-12-01") && prompt.text == "ガス代を入れて");

    let entry = EntryInput { date: "6/13".into(), summary: "ガス代".into(), partner: "".into(), lines: vec![] };
    let input = DraftInput { proposal: Proposal::Create(entry), reason: "x".into() };
    let set = ai.propose(2027, "ガス代 6月", &[input]).unwrap();
    l.hear_ai(id, Message::Did { what: "仕訳を検索".into(), detail: "ガス".into() }).unwrap();
    l.hear_ai(id, Message::Drafted(set)).unwrap();
    l.hear_ai(id, Message::Answered("1件です".into())).unwrap();

    let chat = l.open_chat(id).unwrap();
    assert_eq!((chat.title.as_str(), chat.messages.len()), ("ガス代を入れて", 4));
    let drafted = |l: &Ledger| (l.open_chat(id).unwrap().drafted[0].waiting, l.chats(2027).unwrap()[0].waiting);
    assert_eq!((chat.drafted[0].title.as_str(), drafted(&l)), ("ガス代 6月", (1, 1)));
    let draft = l.pending().unwrap()[0].drafts[0].draft.id;
    l.reject(&[draft]).unwrap();
    assert_eq!(drafted(&l), (0, 0));

    // 続きを頼むと、前のやり取りも渡す
    let (same, prompt) = l.ask_ai(Some(id), "7月も", 2027, today).unwrap();
    assert!(same == id && prompt.text.contains("1件です") && prompt.text.ends_with("7月も"));
    l.rename_chat(id, "ガス代").unwrap();
    assert_eq!(l.rename_chat(id, " "), Err(Error::EmptyTitle));
    assert_eq!((l.chats(2027).unwrap()[0].title.as_str(), l.open_chat(id).unwrap().messages.len()), ("ガス代", 5));

    // チャットは年ごとに分かれ、途中で画面の年を変えても、始めた年のまま
    let (other, prompt) = l.ask_ai(None, "電気代", 2026, today).unwrap();
    assert_eq!((prompt.books, l.chats(2026).unwrap()[0].id, l.chats(2027).unwrap().len()), (Some(2026), other, 1));
    assert_eq!(l.ask_ai(Some(id), "8月も", 2026, today).unwrap().1.books, Some(2027));
    assert_eq!(l.open_chat(99).unwrap_err(), Error::Conflict);
}

#[test]
fn removing_a_chat_keeps_its_drafts() {
    let dir = Folder::new("chat-remove");
    let mut l = dir.ledger();
    let mut ai = Assistant::new(Box::new(dir.store()), "Claude");
    let today = Date::new(2027, 12, 1).unwrap();
    let (id, _) = l.ask_ai(None, "ガス代を入れて", 2027, today).unwrap();
    let (other, _) = l.ask_ai(None, "電気代は?", 2027, today).unwrap();
    let entry = EntryInput { date: "6/13".into(), summary: "ガス代".into(), partner: "".into(), lines: vec![] };
    let set =
        ai.propose(2027, "ガス代", &[DraftInput { proposal: Proposal::Create(entry), reason: "x".into() }]).unwrap();
    l.hear_ai(id, Message::Drafted(set)).unwrap();

    l.remove_chat(id).unwrap();
    assert_eq!(l.chats(2027).unwrap().iter().map(|c| c.id).collect::<Vec<_>>(), [other]);
    assert_eq!(l.open_chat(id).unwrap_err(), Error::Conflict);
    assert_eq!(l.open_chat(other).unwrap().messages.len(), 1);
    assert_eq!(l.pending().unwrap()[0].drafts.len(), 1);
    assert_eq!(l.remove_chat(id), Err(Error::Conflict));
}

#[test]
fn a_chat_changes_only_its_own_year() {
    let dir = Folder::new("chat-year");
    let open = || Box::new(dir.store());
    let mut l = dir.ledger();
    let mut ai = Assistant::new(open(), "Claude").only(Some(2027));
    let id = |name: &str| l.accounts().unwrap().iter().find(|a| a.name == name).unwrap().id;
    let line = |side, account_id| LineInput { side, account_id: Some(account_id), amount: "100".into() };
    let lines = vec![line(Side::Debit, id("消耗品費")), line(Side::Credit, id("現金"))];
    let entry =
        |date: &str| EntryInput { date: date.into(), summary: "本".into(), partner: "".into(), lines: lines.clone() };
    let input = |proposal| [DraftInput { proposal, reason: "x".into() }];
    let old = l.register(2026, &entry("2026/5/1")).unwrap();
    let new = l.register(2027, &entry("2027/5/1")).unwrap();

    let no = Err(Error::OnlyYear(2027));
    assert_eq!(ai.propose(2027, "本", &input(Proposal::Create(entry("2026/6/1")))), no);
    assert_eq!(ai.propose(2026, "本", &input(Proposal::Create(entry("")))), no);
    assert_eq!(ai.propose(2027, "本", &input(Proposal::Delete { no: old, rev: rev(1) })), no);
    assert_eq!(ai.propose(2027, "本", &input(Proposal::Update { no: old, rev: rev(1), after: entry("6/1") })), no);
    assert_eq!(ai.propose(2027, "本", &input(Proposal::Update { no: new, rev: rev(1), after: entry("2026/6/1") })), no);
    assert!(l.pending().unwrap().is_empty());
    // 見るのは、どの年でもできる
    assert_eq!(ai.find_entries(2026, &Filter::default()).unwrap().entries.len(), 1);

    ai.propose(2027, "本", &input(Proposal::Create(entry("6/1")))).unwrap();
    let seen = ai.pending().unwrap()[0].drafts[0].clone();
    assert_eq!(ai.edit_draft(&seen, 2027, &entry("2026/6/1")), Err(Error::OnlyYear(2027)));
    ai.edit_draft(&seen, 2027, &entry("6/2")).unwrap();
    // 年を決めなければ、どの年でも出せる
    let mut free = Assistant::new(open(), "Claude");
    free.propose(2026, "本", &input(Proposal::Delete { no: old, rev: rev(1) })).unwrap();
    let seen = ai.pending().unwrap().into_iter().flat_map(|s| s.drafts).find(|d| d.year == 2026).unwrap();
    assert_eq!(ai.edit_draft(&seen, 2027, &entry("6/2")), Err(Error::OnlyYear(2027)));
}
