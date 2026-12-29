use super::Prompt;
use crate::{AI_GUIDE, Chat, ChatRepository, Date, Message, Result};

const GUIDE: &str = "\
あなたは、帳簿アプリ「まるなげ会計」のチャット欄で、個人事業主を手伝います。
- 返事は短く、会計を知らない人にも分かる言葉で書いてください。記号の飾り(**、#、表)は使えません。
- 金額や仕訳は、必ず道具で確かめてから答えてください。
- 案を出すと、確認するボタンが返事の下に付きます。案の中身を1件ずつ書き並べず、件数と、確認してほしいことだけを書いてください。
- 道具の名前や番号(rev、id)は、返事に出さないでください。";

/// AIに渡す、それまでのやり取りの長さ
const PAST: usize = 40;

/// 頼んだことを残し、AIに渡す文章を作る。`chat` がなければ、`year` の新しいチャットにする。
/// AIは前のやり取りを覚えていないので、毎回まとめて渡す
pub fn ask_ai(
    chats: &mut dyn ChatRepository,
    chat: Option<i64>,
    text: &str,
    year: u16,
    today: Date,
) -> Result<(i64, Prompt)> {
    let chat = match chat {
        Some(id) => {
            let mut chat = chats.find_chat(id)?;
            chat.ask(text)?;
            chat
        }
        None => Chat::start(year, text)?,
    };
    let id = chats.save_chat(&chat)?;
    let year = chat.year;
    let guide = format!(
        "{GUIDE}\n\n{AI_GUIDE}\n\n今日は{today}です。画面では{year}年の帳簿を開いています。年を言われなければ、{year}年のことです。
- ほかの年の帳簿も読めますが、案を出したり直したりできるのは{year}年の分だけです。ほかの年の分を頼まれたら、「ここで作れるのは{year}年の分だけです。左上で○年に切り替えて、もう一度頼んでください」と答えてください。"
    );
    Ok((id, Prompt { guide, text: write(&chat.messages), books: Some(year), paper: None }))
}

fn write(messages: &[Message]) -> String {
    let Some((Message::Asked(now), past)) = messages.split_last() else { return String::new() };
    if past.is_empty() {
        return now.clone();
    }
    let line = |m: &Message| match m {
        Message::Asked(text) => format!("本人: {text}"),
        Message::Answered(text) => format!("あなた: {text}"),
        Message::Did { what, detail } => format!("(道具: {what} {detail})"),
        Message::Drafted(set) => format!("(案を出した。まとまりの番号 {set})"),
    };
    let past: Vec<_> = past[past.len().saturating_sub(PAST)..].iter().map(line).collect();
    format!("これまでのやり取り:\n{}\n\n今の頼みごと:\n{now}", past.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_messages_are_sent_together() {
        let mut chat = Chat::start(2027, "利益は?").unwrap();
        assert_eq!(write(&chat.messages), "利益は?");
        chat.hear(Message::Answered("100円です".into()));
        chat.ask("去年は?").unwrap();
        let text = write(&chat.messages);
        assert_eq!(text, "これまでのやり取り:\n本人: 利益は?\nあなた: 100円です\n\n今の頼みごと:\n去年は?");
    }
}
