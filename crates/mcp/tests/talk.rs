//! AIアプリと同じように、1行ずつJSONでやり取りする
use application::{AccountInput, Assistant, Date, Ledger, Standard};
use infrastructure::SqliteLedger;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, Lines, ReadHalf, WriteHalf};

struct Client {
    to: WriteHalf<DuplexStream>,
    from: Lines<BufReader<ReadHalf<DuplexStream>>>,
    id: i64,
}

impl Client {
    async fn send(&mut self, message: Value) {
        self.to.write_all(format!("{message}\n").as_bytes()).await.unwrap();
    }
    async fn ask(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        self.send(json!({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params})).await;
        loop {
            let line = self.from.next_line().await.unwrap().expect("返事がない");
            let reply: Value = serde_json::from_str(&line).unwrap();
            if reply["id"] == self.id {
                return reply["result"].clone();
            }
        }
    }
    /// 道具を使い、うまくいったかと、返ってきた文字を返す
    async fn call(&mut self, name: &str, arguments: Value) -> (bool, String) {
        let r = self.ask("tools/call", json!({"name": name, "arguments": arguments})).await;
        (r["isError"] != true, r["content"][0]["text"].as_str().unwrap_or_default().to_owned())
    }
    async fn read(&mut self, name: &str, arguments: Value) -> Value {
        let (ok, text) = self.call(name, arguments).await;
        assert!(ok, "{text}");
        serde_json::from_str(&text).unwrap()
    }
}

#[test]
fn an_ai_reads_the_books_and_proposes() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(talk());
}

async fn talk() {
    let dir = std::env::temp_dir().join(format!("marunage-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let open = || Box::new(SqliteLedger::open(&dir.join("ledger.db")).unwrap());
    let mut ledger = Ledger::new(open());
    let (here, there) = tokio::io::duplex(1 << 16);
    let server = mcp::Server::new(Assistant::new(open(), "AI"), || Date::new(2027, 5, 1));
    // やり取りは、同じスレッドの中で交互に進む
    let serving = async {
        mcp::serve(server, tokio::io::split(there)).await.unwrap();
    };
    let talking = async {
        let (from, to) = tokio::io::split(here);
        let mut c = Client { to, from: BufReader::new(from).lines(), id: 0 };
        let me = json!({"name": "claude-code", "version": "1"});
        let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": me});
        let info = c.ask("initialize", hello).await;
        assert_eq!(info["serverInfo"]["name"], "marunage");
        c.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).await;

        // 承認や登録の道具はない
        let tools = c.ask("tools/list", json!({})).await;
        let mut names: Vec<_> =
            tools["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        names.sort_unstable();
        let expected = [
            "entry_history",
            "find_missing",
            "get_balances",
            "list_accounts",
            "list_drafts",
            "propose_changes",
            "search_entries",
            "update_draft",
        ];
        assert_eq!(names, expected);

        let power = |date: &str| {
            json!({"kind": "create", "reason": "検針票", "entry": {
                "date": date, "summary": "電気代",
                "debits": [{"account": "水道光熱費", "amount": 5000}], "credits": [{"account": "普通預金", "amount": 5000}],
            }})
        };
        let set = json!({"year": 2027, "title": "電気代", "changes": [power("2027-01-13"), power("2027-02-13"), power("2027-03-13")]});
        let (ok, text) = c.call("propose_changes", set).await;
        assert!(ok, "{text}");
        // 承認するまで、帳簿には入らない
        assert_eq!(c.read("search_entries", json!({"year": 2027})).await["count"], 0);
        let sets = ledger.pending().unwrap();
        assert_eq!(sets[0].created_by, "Claude");
        ledger.approve(&sets[0].drafts.iter().map(|d| &d.draft).collect::<Vec<_>>()).unwrap();

        let found =
            c.read("search_entries", json!({"year": 2027, "text": "電気", "month": 2, "account": "普通預金"})).await;
        assert_eq!((&found["count"], &found["entries"][0]["debits"][0]["account"]), (&json!(1), &json!("水道光熱費")));
        assert_eq!(c.read("get_balances", json!({"year": 2027})).await["profit"], -15000);
        let missing = c.read("find_missing", json!({"year": 2027})).await;
        assert_eq!(missing[0]["missing"], json!(["2027-04-13"]));

        // 1件でも正しくなければ、どれも出さない。何が悪いかを返す
        let mut wrong = power("2027-04-13");
        wrong["entry"]["debits"][0]["account"] = json!("電気");
        let set = json!({"year": 2027, "title": "x", "changes": [power("2027-04-13"), wrong]});
        let (ok, text) = c.call("propose_changes", set).await;
        assert!(!ok && text.starts_with("2件目") && text.contains("電気"), "{text}");
        let stale =
            json!({"year": 2027, "title": "x", "changes": [{"kind": "delete", "no": 1, "rev": 9, "reason": "二重"}]});
        let (ok, text) = c.call("propose_changes", stale).await;
        assert!(!ok && text.contains("rev"), "{text}");
        assert!(ledger.pending().unwrap().is_empty());

        // 分からないところは空けて出し、あとから直せる
        let mut blank = power("2027-04-13");
        blank["entry"]["debits"][0] = json!({});
        blank["entry"]["credits"][0] = json!({"account": "普通預金"});
        c.call("propose_changes", json!({"year": 2027, "title": "電気代 4月", "changes": [blank]})).await;
        let drafts = c.read("list_drafts", json!({})).await;
        let draft = &drafts[0]["drafts"][0];
        assert!(draft["problem"].is_string() && draft["debits"] == json!([{}]), "{draft}");
        let fix = json!({"id": draft["id"], "year": 2027, "entry": power("2027-04-14")["entry"]});
        let (ok, text) = c.call("update_draft", fix).await;
        assert!(ok, "{text}");
        assert_eq!(ledger.pending().unwrap()[0].drafts[0].draft.problem(), None);
        assert_eq!(c.read("entry_history", json!({"no": 1})).await[0]["action"], "作成");
        // 候補に出さない科目は一覧にないが、入っている仕訳は探せるし、直せる
        let utilities = ledger.all_accounts().unwrap().into_iter().find(|a| a.is(Standard::Utilities)).unwrap();
        let off = AccountInput { name: utilities.name.to_string(), place: utilities.place, shown: false };
        ledger.change_account(utilities.id, &off).unwrap();
        let shown = c.read("list_accounts", json!({})).await;
        assert!(!shown.as_array().unwrap().iter().any(|a| a["name"] == "水道光熱費"), "{shown}");
        assert_eq!(c.read("search_entries", json!({"year": 2027, "account": "水道光熱費"})).await["count"], 3);
        let fix = json!({"id": draft["id"], "year": 2027, "entry": power("2027-04-15")["entry"]});
        let (ok, text) = c.call("update_draft", fix).await;
        assert!(ok, "{text}");
        // 自動の仕訳だけが使う科目は、AIにも使わせない
        let (ok, text) = c.call("search_entries", json!({"year": 2027, "account": "期首商品棚卸高"})).await;
        assert!(!ok && text.contains("期首商品棚卸高"), "{text}");
        // 名前を頼みごとに付けてくるAIもある
        let meta = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": {"name": "codex-mcp-client", "version": "1"},
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        let set = json!({"year": 2027, "title": "電気代 5月", "changes": [power("2027-05-13")]});
        c.ask("tools/call", json!({"name": "propose_changes", "arguments": set, "_meta": meta})).await;
        assert_eq!(ledger.pending().unwrap()[1].created_by, "Codex");
        // 両方の端を閉じると、相手も終わる
    };
    tokio::join!(serving, talking);
    let _ = std::fs::remove_dir_all(&dir);
}
