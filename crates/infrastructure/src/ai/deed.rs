use application::Message;
use serde_json::Value;

/// AIが道具を使ったことを、人が読む言葉にする。知らせるまでもないものは `None`
pub fn deed(tool: &str, input: &Value) -> Option<Message> {
    let text_in = |of: &Value, key: &str| of[key].as_str().unwrap_or_default().to_owned();
    let text = |key: &str| text_in(input, key);
    let year = || input["year"].as_i64().map(|y| format!("{y}年")).unwrap_or_default();
    let (what, detail) = match tool {
        "search_entries" => {
            let month = input["month"].as_i64().map(|m| format!("{m}月")).unwrap_or_default();
            let word = Some(text("text")).filter(|t| !t.is_empty()).map(|t| format!("「{t}」")).unwrap_or_default();
            let all = [year() + &month, text("account"), word];
            ("仕訳を検索", all.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("  "))
        }
        "entry_history" => ("仕訳の履歴を確認", format!("No.{}", input["no"])),
        "get_balances" => ("帳簿を集計", year()),
        "find_missing" => ("抜けを確認", year()),
        "list_drafts" => ("承認待ちを確認", String::new()),
        "update_draft" => ("下書きを修正", text_in(&input["entry"], "summary")),
        _ => return None,
    };
    Some(Message::Did { what: what.into(), detail })
}
