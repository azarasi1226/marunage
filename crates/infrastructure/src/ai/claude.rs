use super::{
    listener::Listener,
    place::{Place, in_wsl, quiet},
};
use application::{Ai, Error, Heard, PaperKind, Prompt, Result};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::json;
use std::{
    collections::BTreeSet,
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Stdio},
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
        let found = Place::find();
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
}
