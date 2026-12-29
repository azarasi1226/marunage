//! Claude Codeから届く知らせ。
use super::deed::deed;
use application::{Error, Heard, Message, Result};
use serde_json::Value;
use std::collections::HashSet;

/// 1行ずつ届く知らせを読む
#[derive(Default)]
pub struct Listener {
    /// 返事を待っている案
    proposing: HashSet<String>,
    /// 最後の知らせ。まだなら `None`
    pub end: Option<Result<()>>,
}

impl Listener {
    pub fn read(&mut self, event: &Value, hear: &mut dyn FnMut(Heard)) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
