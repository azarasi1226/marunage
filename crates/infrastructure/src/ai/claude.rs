use super::deed::deed;
use application::{Ai, Error, Heard, Message, PaperKind, Prompt, Result};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

/// 帳簿の道具だけを使わせ、ファイルやコマンドには触らせない。
/// 本人のClaude Codeの設定(ほかのMCP、フック、覚え書き)も使わない
const ARGS: [&str; 19] = [
    "-p",
    "--model",
    "sonnet",
    "--tools",
    "",
    "--strict-mcp-config",
    "--mcp-config",
    "mcp.json",
    "--setting-sources",
    "",
    "--allowedTools",
    "mcp__marunage",
    "--permission-mode",
    "dontAsk",
    "--no-session-persistence",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
];
/// 画像を渡すときは、JSONで頼む
const WITH_PAPER: [&str; 2] = ["--input-format", "stream-json"];
const GUIDE: [&str; 2] = ["--system-prompt-file", "guide.txt"];

#[derive(Clone)]
enum Place {
    /// そのまま起動できる
    Here(PathBuf),
    /// WSLの中にある
    Wsl,
}

/// Claude Code。本人のログインを使うので、APIキーはいらない
pub struct ClaudeCode {
    book: PathBuf,
    server: PathBuf,
    folder: PathBuf,
    place: Mutex<Option<Place>>,
    desks: Desks,
}

/// 同時に頼んでも指示が混ざらないように、1つずつ別のフォルダを使う。空いた番号は使い回す
#[derive(Default)]
struct Desks(Mutex<BTreeSet<usize>>);

struct Seat<'a>(&'a Desks, usize);

impl Desks {
    fn sit(&self) -> Seat<'_> {
        let mut used = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let free = (0..).find(|n| !used.contains(n)).unwrap_or_default();
        used.insert(free);
        Seat(self, free)
    }
}

impl Drop for Seat<'_> {
    fn drop(&mut self) {
        self.0.0.lock().unwrap_or_else(PoisonError::into_inner).remove(&self.1);
    }
}

impl ClaudeCode {
    /// `server` は `book` を開くMCPサーバー。渡すファイルは `folder` に置く
    pub fn new(book: &Path, server: PathBuf, folder: &Path) -> Self {
        // 帳簿ごとにフォルダを分け、ほかの窓の帳簿と混ざらないようにする
        let mut hash = DefaultHasher::new();
        book.hash(&mut hash);
        Self {
            book: book.into(),
            server,
            folder: folder.join(format!("{:016x}", hash.finish())),
            place: Mutex::default(),
            desks: Desks::default(),
        }
    }

    fn place(&self) -> Option<Place> {
        self.place.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn start(&self, place: &Place, prompt: &Prompt, folder: &Path) -> std::io::Result<Child> {
        std::fs::create_dir_all(folder)?;
        let wsl = matches!(place, Place::Wsl);
        let server = if wsl { in_wsl(&self.server.to_string_lossy()) } else { self.server.to_string_lossy().into() };
        // 年を渡すと、案を出せるのはその年だけになる
        let books =
            prompt.books.map(|year| json!({"marunage": {"command": server, "args": [self.book, year.to_string()]}}));
        let mcp = json!({"mcpServers": books.unwrap_or_else(|| json!({}))});
        std::fs::write(folder.join("mcp.json"), mcp.to_string())?;
        std::fs::write(folder.join("guide.txt"), &prompt.guide)?;
        let args = ARGS.iter().chain(WITH_PAPER.iter().filter(|_| prompt.paper.is_some())).chain(&GUIDE);
        let mut command = match place {
            Place::Here(program) => {
                let mut c = quiet(program);
                // Claude Codeが、隣にあるNode.jsで動く入れ方もある
                let path = std::env::var_os("PATH").unwrap_or_default();
                let near = program.parent().map(Path::to_path_buf).into_iter().chain(std::env::split_paths(&path));
                if let Ok(path) = std::env::join_paths(near) {
                    c.env("PATH", path);
                }
                c.args(args).current_dir(folder);
                c
            }
            Place::Wsl => {
                let words: Vec<_> = args.map(|a| if a.is_empty() { "''" } else { a }).collect();
                let run = format!("export PATH=\"$HOME/.local/bin:$PATH\"\nexec claude {}\n", words.join(" "));
                std::fs::write(folder.join("run.sh"), run)?;
                let mut c = quiet("wsl.exe");
                c.arg("--cd").arg(folder).args(["-e", "bash", "-l", "run.sh"]);
                c
            }
        };
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
    }
}

impl Ai for ClaudeCode {
    fn name(&self) -> &'static str {
        "Claude"
    }

    fn find(&self) -> bool {
        let found = native().map(Place::Here).or_else(|| in_wsl_found().then_some(Place::Wsl));
        let ready = found.is_some();
        *self.place.lock().unwrap_or_else(PoisonError::into_inner) = found;
        ready
    }

    fn ask(&self, prompt: &Prompt, stop: &AtomicBool, hear: &mut dyn FnMut(Heard)) -> Result<()> {
        let failed = |e: std::io::Error| Error::Ai(format!("Claude Codeを動かせませんでした: {e}"));
        let place = self.place().ok_or_else(|| Error::Ai("Claude Codeが見つかりません".into()))?;
        let seat = self.desks.sit();
        let folder = self.folder.join(seat.1.to_string());
        let mut child = self.start(&place, prompt, &folder).map_err(failed)?;
        let (to, from) = (child.stdin.take(), child.stdout.take());
        let (child, done) = (Mutex::new(child), AtomicBool::new(false));
        let kill = || child.lock().unwrap_or_else(PoisonError::into_inner).kill();
        thread::scope(|s| {
            s.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    if stop.load(Ordering::Relaxed) {
                        let _ = kill();
                        return;
                    }
                    thread::sleep(Duration::from_millis(50));
                }
            });
            // 相手が先に終わっていれば書けないが、その理由は下で受け取る
            let _ = to.map(|mut to| to.write_all(message(prompt).as_bytes()));
            let mut listener = Listener::default();
            for line in from.into_iter().flat_map(|f| BufReader::new(f).lines()) {
                let Ok(line) = line else { break };
                if let Ok(event) = serde_json::from_str(&line) {
                    listener.read(&event, hear);
                }
            }
            done.store(true, Ordering::Relaxed);
            let _ = child.lock().unwrap_or_else(PoisonError::into_inner).wait();
            if stop.load(Ordering::Relaxed) {
                return Ok(());
            }
            listener.end.unwrap_or_else(|| Err(Error::Ai("AIが途中で終わりました。もう一度頼んでください".into())))
        })
    }
}

/// 頼みごとを、Claude Codeが読む形にする
fn message(prompt: &Prompt) -> String {
    let Some(paper) = &prompt.paper else { return prompt.text.clone() };
    let (kind, media) = match paper.kind {
        PaperKind::Jpeg => ("image", "image/jpeg"),
        PaperKind::Pdf => ("document", "application/pdf"),
    };
    let source = json!({"type": "base64", "media_type": media, "data": BASE64_STANDARD.encode(&paper.data)});
    let content = json!([{"type": kind, "source": source}, {"type": "text", "text": prompt.text}]);
    format!("{}\n", json!({"type": "user", "message": {"role": "user", "content": content}}))
}

/// 1行ずつ届く知らせを読む
#[derive(Default)]
struct Listener {
    /// 返事を待っている案
    proposing: HashSet<String>,
    end: Option<Result<()>>,
}

impl Listener {
    fn read(&mut self, event: &Value, hear: &mut dyn FnMut(Heard)) {
        let blocks = || event["message"]["content"].as_array().into_iter().flatten();
        match event["type"].as_str() {
            Some("stream_event") => {
                if let Some(text) = event["event"]["delta"]["text"].as_str() {
                    hear(Heard::More(text.into()));
                }
            }
            Some("assistant") => {
                for block in blocks() {
                    match block["type"].as_str() {
                        Some("text") => {
                            let text = block["text"].as_str().unwrap_or_default().trim();
                            hear(Heard::Message(Message::Answered(text.into())));
                        }
                        Some("tool_use") => {
                            let name = block["name"].as_str().unwrap_or_default();
                            let tool = name.trim_start_matches("mcp__marunage__");
                            if tool == "propose_changes" {
                                // うまくいったと分かってから知らせる
                                self.proposing.insert(block["id"].as_str().unwrap_or_default().into());
                            } else if let Some(did) = deed(tool, &block["input"]) {
                                hear(Heard::Message(did));
                            }
                        }
                        _ => {}
                    }
                }
            }
            Some("user") => {
                for block in blocks() {
                    let id = block["tool_use_id"].as_str().unwrap_or_default();
                    if self.proposing.remove(id)
                        && let Some(set) = drafted(&block["content"])
                    {
                        hear(Heard::Message(Message::Drafted(set)));
                    }
                }
            }
            Some("result") => {
                let failed = event["is_error"] == true;
                let text = event["result"].as_str().unwrap_or_default();
                self.end = Some(if failed { Err(Error::Ai(reason(text))) } else { Ok(()) });
            }
            _ => {}
        }
    }
}

/// 道具の返事から、下書きのまとまりの番号を取り出す。断られていれば `None`
fn drafted(content: &Value) -> Option<i64> {
    let text = content.as_str().or_else(|| content[0]["text"].as_str())?;
    serde_json::from_str::<Value>(text).ok()?["set"].as_i64()
}

fn reason(text: &str) -> String {
    if text.contains("/login") {
        return "Claude Codeにログインしていません。ターミナルでclaudeを開いて、ログインしてください".into();
    }
    if text.is_empty() { "AIが返事を作れませんでした".into() } else { text.into() }
}

/// 黒い画面を出さずに起動する
fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn native() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["claude.exe", "claude.cmd"] } else { &["claude"] };
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::home_dir().map(|h| h.join(".local").join("bin"));
    // Macの画面から開いたソフトには、ターミナルのPATHが届かない
    let brew: &[&str] = if cfg!(target_os = "macos") { &["/opt/homebrew/bin", "/usr/local/bin"] } else { &[] };
    let folders = home.into_iter().chain(std::env::split_paths(&path)).chain(brew.iter().map(PathBuf::from));
    folders.flat_map(|dir| names.iter().map(move |n| dir.join(n))).find(|p| p.is_file())
}

fn in_wsl_found() -> bool {
    let look = "export PATH=\"$HOME/.local/bin:$PATH\"; command -v claude";
    let mut command = quiet("wsl.exe");
    command.args(["-e", "bash", "-lc", look]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cfg!(windows) && command.status().is_ok_and(|s| s.success())
}

/// Windowsのファイルの場所を、WSLの中での場所にする
fn in_wsl(path: &str) -> String {
    let path = path.trim_start_matches(r"\\?\").replace('\\', "/");
    let shared = path.trim_start_matches("UNC").trim_start_matches('/');
    for host in ["wsl.localhost/", "wsl$/"] {
        // wsl.localhost/Ubuntu/home/... の形
        if let Some((_, rest)) = shared.strip_prefix(host).and_then(|s| s.split_once('/')) {
            return format!("/{rest}");
        }
    }
    match path.split_once(':') {
        Some((drive, rest)) => format!("/mnt/{}{rest}", drive.to_lowercase()),
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_gets_their_own_folder() {
        let desks = Desks::default();
        let (a, b) = (desks.sit(), desks.sit());
        assert_eq!((a.1, b.1), (0, 1));
        drop(a);
        assert_eq!((desks.sit().1, b.1), (0, 1));
    }

    #[test]
    fn paths_are_changed_for_wsl() {
        assert_eq!(in_wsl(r"C:\Users\a b\m.exe"), "/mnt/c/Users/a b/m.exe");
        assert_eq!(in_wsl(r"\\?\C:\m.exe"), "/mnt/c/m.exe");
        assert_eq!(in_wsl(r"\\wsl.localhost\Ubuntu\home\m.exe"), "/home/m.exe");
        assert_eq!(in_wsl(r"\\?\UNC\wsl$\Ubuntu\home\m.exe"), "/home/m.exe");
    }

    fn hear(events: &[Value]) -> (Vec<Heard>, Option<Result<()>>) {
        let (mut heard, mut listener) = (vec![], Listener::default());
        events.iter().for_each(|e| listener.read(e, &mut |h| heard.push(h)));
        (heard, listener.end)
    }

    #[test]
    fn reads_words_and_work() {
        let tool = |id: &str, name: &str, input: Value| {
            json!({"type": "assistant", "message": {"content": [
                {"type": "tool_use", "id": id, "name": format!("mcp__marunage__{name}"), "input": input}]}})
        };
        let result = |id: &str, text: &str| {
            json!({"type": "user", "message": {"content": [
                {"type": "tool_result", "tool_use_id": id, "content": [{"type": "text", "text": text}]}]}})
        };
        let did = |what: &str, detail: &str| Heard::Message(Message::Did { what: what.into(), detail: detail.into() });
        let (heard, end) = hear(&[
            json!({"type": "system", "subtype": "init"}),
            tool("a", "list_accounts", json!({})),
            tool("b", "search_entries", json!({"year": 2027, "month": 2, "text": "ガス"})),
            tool("c", "propose_changes", json!({"changes": [{}, {}]})),
            result("c", "2件目: 科目がありません"),
            tool("d", "propose_changes", json!({"changes": [{}, {}]})),
            result("d", r#"{"set":7,"count":2}"#),
            json!({"type": "stream_event", "event": {"type": "content_block_delta", "delta": {"type": "text_delta", "text": "2件"}}}),
            json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "2件です\n"}]}}),
            json!({"type": "result", "subtype": "success", "is_error": false, "result": "2件です"}),
        ]);
        let expected = [
            did("仕訳を検索", "2027年2月  「ガス」"),
            Heard::Message(Message::Drafted(7)),
            Heard::More("2件".into()),
            Heard::Message(Message::Answered("2件です".into())),
        ];
        assert_eq!((heard.as_slice(), end), (&expected[..], Some(Ok(()))));
    }

    #[test]
    fn tells_why_it_failed() {
        let (_, end) =
            hear(&[json!({"type": "result", "is_error": true, "result": "Not logged in · Please run /login"})]);
        assert!(end.unwrap().unwrap_err().to_string().contains("ログイン"));
    }
}
