//! 金額の入力欄。打ちやすくするためのもので、金額の決まりは [`application::Amount`] が確かめる。
use crate::ui::{AmountData, AppWindow, Typed};
use slint::ComponentHandle;

/// 金額に使える桁の数
const DIGITS: usize = 12;

pub fn wire(window: &AppWindow) {
    window.global::<AmountData>().on_pick(|raw, before| {
        let text = pick(&raw).unwrap_or_else(|| before.to_string());
        // 打ったところより後ろの文字は変わらないので、そこからカーソルの位置が分かる
        let after = raw.chars().rev().zip(before.chars().rev()).take_while(|(a, b)| a == b).count();
        let cursor = text.len().saturating_sub(after) as i32;
        Typed { text: text.into(), cursor }
    });
}

/// 数字とカンマを拾う。`¥1,200円` のように、金額が1つだけ読み取れるときに限る。
/// `1.5` や `-500` から記号だけを除くと違う金額になるので、`None` にする
fn pick(raw: &str) -> Option<String> {
    if raw.trim().is_empty() {
        return Some(String::new());
    }
    let half: Vec<char> = raw.chars().map(half).collect();
    let mut parts = half.split(|c| !c.is_ascii_digit() && *c != ',').filter(|p| p.iter().any(char::is_ascii_digit));
    let (Some(part), None) = (parts.next(), parts.next()) else { return None };
    let first = half.iter().position(char::is_ascii_digit)?;
    let minus = half[..first].iter().any(|c| matches!(c, '-' | '−' | '‐' | '–' | 'ー' | '▲' | '△'));
    let digits = part.iter().filter(|c| c.is_ascii_digit()).count();
    (!minus && digits <= DIGITS).then(|| part.iter().collect())
}

/// 全角の数字とカンマを半角にする
fn half(c: char) -> char {
    match c {
        '０'..='９' => char::from(b'0' + (c as u32 - '０' as u32) as u8),
        '，' => ',',
        '－' => '-',
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_digits_and_commas_stay() {
        for (raw, text) in [
            ("5,280", "5,280"),
            ("５，２８０", "5,280"),
            ("¥1,200", "1,200"),
            ("1,200円(税込)", "1,200"),
            (" 1200\n", "1200"),
            ("5s", "5"),
            ("999,999,999,999", "999,999,999,999"),
            ("", ""),
        ] {
            assert_eq!(pick(raw).as_deref(), Some(text), "{raw}");
        }
    }

    #[test]
    fn unclear_amounts_are_not_guessed() {
        for raw in ["5,2s80", "1.5", "-500", "▲500", "－500", "6/13", "1,200 3,400", "あ", ",", "1000000000000"] {
            assert_eq!(pick(raw), None, "{raw}");
        }
    }
}
