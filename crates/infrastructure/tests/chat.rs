//! チャットの保存と、出した下書きとのつながり
use application::{Date, DraftInput, EntryInput, Error, Ledger, Message, Proposal};
use infrastructure::SqliteLedger;

#[test]
fn chats_are_kept_with_their_drafts() {
    let dir = std::env::temp_dir().join(format!("marunage-chat-{}", std::process::id()));
    let open = || SqliteLedger::open(&dir.join("a.db")).unwrap();
    let mut l = Ledger::new(Box::new(open()));
    let mut ai = application::Assistant::new(Box::new(open()), "Claude");
    let today = Date::new(2027, 12, 1).unwrap();

    assert_eq!(l.ask_ai(None, " ", 2027, today).unwrap_err(), Error::NothingAsked);
    assert!(l.chats().unwrap().is_empty());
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
    let drafted = |l: &Ledger| (l.open_chat(id).unwrap().drafted[0].waiting, l.chats().unwrap()[0].waiting);
    assert_eq!((chat.drafted[0].title.as_str(), drafted(&l)), ("ガス代 6月", (1, 1)));
    let draft = l.pending().unwrap()[0].drafts[0].draft.id;
    l.reject(&[draft]).unwrap();
    assert_eq!(drafted(&l), (0, 0));

    // 続きを頼むと、前のやり取りも渡す
    let (same, prompt) = l.ask_ai(Some(id), "7月も", 2027, today).unwrap();
    assert!(same == id && prompt.text.contains("1件です") && prompt.text.ends_with("7月も"));
    l.rename_chat(id, "ガス代").unwrap();
    assert_eq!(l.rename_chat(id, " "), Err(Error::EmptyTitle));
    assert_eq!((l.chats().unwrap()[0].title.as_str(), l.open_chat(id).unwrap().messages.len()), ("ガス代", 5));
    assert_eq!(l.open_chat(99).unwrap_err(), Error::Conflict);
    drop((l, ai));
    let _ = std::fs::remove_dir_all(&dir);
}
