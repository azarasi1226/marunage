//! 承認待ちのカードの並べ方。同じものを束ね、開いた束と直しているカードの場所を取る。
use crate::ui::{AppWindow, Bundle, Card, CardSide, Group, Need, Place, ReviewData};
use crate::{list, yen};
use slint::{ComponentHandle, Model, ModelRc};

/// カードの間。ui/review.slint の gap と合わせる
const GAP: f32 = 28.0;
/// 開いた束の中のカードの間
const INNER_GAP: f32 = 20.0;
const FOOT: f32 = 16.0;

/// 並べるもの1つ。`span` は横に何枚分か
struct Item {
    span: usize,
    height: f32,
}

/// 並べる順に場所を決める。広いものは押したカードの段にそのまま広げ、同じ段のほかのカードは、横の空きか下に回す
fn flow(items: &[Item], columns: usize, gap: f32) -> (Vec<Place>, f32) {
    let mut places = vec![Place::default(); items.len()];
    let mut rest: Vec<usize> = (0..items.len()).collect();
    let mut y = 0.0;
    let place =
        |column: usize, y: f32, span: usize, height: f32| Place { column: column as i32, y, span: span as i32, height };
    let tallest = |of: &[usize]| of.iter().map(|i| items[*i].height).fold(0.0, f32::max);
    while !rest.is_empty() {
        let row = &rest[..rest.len().min(columns)];
        let mut used = vec![];
        let mut height = tallest(row);
        if let Some(n) = row.iter().position(|i| items[*i].span > 1) {
            let wide = row[n];
            let span = items[wide].span.min(columns);
            let left = n.min(columns - span);
            height = items[wide].height;
            places[wide] = place(left, y, span, height);
            used.push(wide);
            // 横の空きに、入るだけ縦に積む
            let free: Vec<usize> = (0..columns).filter(|c| *c < left || *c >= left + span).collect();
            let small: Vec<usize> = rest.iter().copied().filter(|i| items[*i].span == 1).collect();
            if !free.is_empty() {
                let one = tallest(&small[..small.len().min(free.len())]);
                let deep = (((height + gap) / (one + gap)) as usize).max(1);
                for (n, i) in small.iter().take(free.len() * deep).enumerate() {
                    places[*i] = place(free[n % free.len()], y + (n / free.len()) as f32 * (one + gap), 1, one);
                    used.push(*i);
                    height = height.max(one);
                }
            }
        } else {
            for (column, i) in row.iter().enumerate() {
                places[*i] = place(column, y, 1, height);
            }
            used.extend(row);
        }
        rest.retain(|i| !used.contains(i));
        y += height + gap;
    }
    (places, (y - gap).max(0.0))
}

fn lines(side: &CardSide) -> usize {
    side.names.split('\n').count()
}

/// カードの高さ。束の中のカードは、科目を出さない
fn height(card: &Card, many: bool, inside: bool) -> f32 {
    let sides = [&card.debit, &card.credit];
    let body = if sides.iter().any(|s| !s.before.is_empty()) {
        56.0
    } else if sides.iter().any(|s| s.unknown) {
        34.0
    } else {
        sides.iter().map(|s| lines(s)).max().unwrap_or(1) as f32 * 20.0
    };
    let days = if many { 32.0 } else { 0.0 };
    let partner = if card.partner.is_empty() { 0.0 } else { 22.0 };
    let twin = if card.twin.is_empty() { 0.0 } else { 24.0 };
    let buttons =
        if card.kind == 3 || [Need::Twin, Need::Stale, Need::Private].contains(&card.need) { 42.0 } else { 0.0 };
    days + partner + twin + buttons + if inside { 92.0 } else { 136.0 + body }
}

/// 束の表に出すカード。1件だけなら、そのカードのまま
fn face(name: &str, cards: &[Card], amounts: &[i64]) -> Card {
    let first = cards[0].clone();
    if cards.len() == 1 {
        return first;
    }
    let days: Vec<_> = cards.iter().map(|c| c.date.as_str()).filter(|d| !d.is_empty()).collect();
    let date = match (days.first(), days.last()) {
        (Some(from), Some(to)) if from != to => format!("{from}〜{to}"),
        (from, _) => from.copied().unwrap_or_default().into(),
    };
    let total: i64 = amounts.iter().sum();
    let side = |s: CardSide| CardSide { amounts: "".into(), ..s };
    let partner = first.partner.clone();
    Card {
        name: name.into(),
        // 取引先は、全部同じときだけ束の表に出す
        partner: if cards.iter().all(|c| c.partner == partner) { partner } else { "".into() },
        date: date.into(),
        amount: if total == 0 { "金額が不明".into() } else { format!("{}円", yen(total)).into() },
        twin: "".into(),
        paper: false,
        checked: cards.iter().all(|c| c.checked),
        debit: side(first.debit),
        credit: side(first.credit),
        ..first
    }
}

/// 同じ科目で、同じ理由で並ぶカードを束ねる。`cards` は日付の順に1件以上。`amounts` はその金額
pub fn bundle(name: &str, reason: &str, simple: bool, mut cards: Vec<Card>, amounts: &[i64]) -> Bundle {
    let face = face(name, &cards, amounts);
    if cards.len() > 1 && !face.partner.is_empty() {
        cards.iter_mut().for_each(|c| c.partner = "".into());
    }
    let [debit, credit] = [&face.debit, &face.credit].map(|s| format!("{}<{}", s.names, s.before));
    Bundle {
        key: format!("{} {:?} {} {name} {debit} {credit}", face.kind, face.need, face.alert).into(),
        count: cards.len() as i32,
        picked: cards.iter().filter(|c| c.checked).count() as i32,
        reason: reason.into(),
        titled: cards.iter().any(|c| c.name != name),
        simple,
        open: false,
        place: Place::default(),
        cards: list(cards),
        face,
    }
}

/// 今の画面の広さと、開いている束と、直しているカードに合わせて置く
fn arrange_groups(data: &ReviewData, groups: Vec<Group>) -> Vec<Group> {
    let columns = data.get_columns().max(1) as usize;
    let inner_columns = data.get_inner().max(1) as usize;
    // 開いた束の見出しの高さ。狭いときは2段になる
    let head = if data.get_narrow() { 106.0 } else { 64.0 };
    let (open, editing, editor) = (data.get_open(), data.get_editing(), data.get_editor_height());
    let item = |card: &Card, inside: bool| {
        if card.id == editing {
            Item { span: 2, height: editor }
        } else {
            Item { span: 1, height: height(card, false, inside) }
        }
    };
    let is_open = |b: &Bundle| b.count > 1 && b.key == open;
    let calm = |g: &Group| {
        let one = g.bundles.row_data(0).filter(|_| g.bundles.row_count() == 1);
        one.is_some_and(|b| !is_open(&b) && !(b.count == 1 && b.face.id == editing))
    };
    // 変更と削除が1つずつなら、横に並べる
    let pair = columns > 1 && groups.len() == 4 && calm(&groups[2]) && calm(&groups[3]);
    let arrange = |(i, g): (usize, Group)| {
        let columns = if pair && i >= 2 { 1 } else { columns };
        let mut bundles: Vec<Bundle> = g.bundles.iter().collect();
        let mut items = vec![];
        for b in &mut bundles {
            b.open = is_open(b);
            if !b.open {
                items.push(if b.count == 1 {
                    item(&b.face, false)
                } else {
                    Item { span: 1, height: height(&b.face, true, false) }
                });
                continue;
            }
            let cards: Vec<Card> = b.cards.iter().collect();
            let (places, inner) =
                flow(&cards.iter().map(|c| item(c, true)).collect::<Vec<_>>(), inner_columns, INNER_GAP);
            b.cards = list(cards.into_iter().zip(places).map(|(c, place)| Card { place, ..c }));
            // 1列しかなくても、開いた束として置く
            items.push(Item { span: columns.max(2), height: head + inner + FOOT });
        }
        let (places, height) = flow(&items, columns, GAP);
        bundles.iter_mut().zip(places).for_each(|(b, place)| b.place = place);
        Group { height, pair, bundles: list(bundles), ..g }
    };
    let mut groups: Vec<Group> = groups.into_iter().enumerate().map(arrange).collect();
    if pair {
        let tall = groups[2].height.max(groups[3].height);
        groups[2..].iter_mut().for_each(|g| g.height = tall);
    }
    groups
}

/// 並びが同じなら、変わったカードだけを描き直す
fn put(data: &ReviewData, groups: Vec<Group>) {
    fn put<T: Clone + PartialEq + 'static>(model: &ModelRc<T>, i: usize, row: T) {
        if model.row_data(i).as_ref() != Some(&row) {
            model.set_row_data(i, row);
        }
    }
    let old = data.get_groups();
    let ids =
        |g: &Group| -> Vec<Vec<i32>> { g.bundles.iter().map(|b| b.cards.iter().map(|c| c.id).collect()).collect() };
    if old.row_count() != groups.len() {
        data.set_groups(list(groups));
        return;
    }
    for (i, new) in groups.into_iter().enumerate() {
        let was = old.row_data(i).unwrap_or_default();
        if ids(&was) != ids(&new) {
            old.set_row_data(i, new);
            continue;
        }
        for (n, b) in new.bundles.iter().enumerate() {
            let cards = was.bundles.row_data(n).unwrap_or_default().cards;
            b.cards.iter().enumerate().for_each(|(i, c)| put(&cards, i, c));
            put(&was.bundles, n, Bundle { cards, ..b });
        }
        put(&old, i, Group { bundles: was.bundles, ..new });
    }
}

/// 中身を描き直す
pub fn put_groups(window: &AppWindow, groups: Vec<Group>) {
    let data = window.global::<ReviewData>();
    data.set_gliding(false);
    put(&data, arrange_groups(&data, groups));
}

/// 中身はそのままで、並べ直す
pub fn arrange(window: &AppWindow, glide: bool) {
    let data = window.global::<ReviewData>();
    data.set_gliding(glide);
    put(&data, arrange_groups(&data, data.get_groups().iter().collect()));
}

/// このカードが入っている束を開く
pub fn reveal(window: &AppWindow, id: i32) {
    let data = window.global::<ReviewData>();
    let has = |b: &Bundle| b.cards.iter().any(|c| c.id == id);
    if let Some(b) = data.get_groups().iter().flat_map(|g| g.bundles.iter().collect::<Vec<_>>()).find(has) {
        data.set_open(if b.count > 1 { b.key } else { "".into() });
    }
    arrange(window, true);
}

/// 束から抜けて1枚になったカードに、少しの間だけ色を付ける
pub fn show_moved(window: &AppWindow, id: i32) {
    let data = window.global::<ReviewData>();
    let alone = |g: Group| g.bundles.iter().any(|b| b.count == 1 && b.face.id == id);
    if !data.get_open().is_empty() && data.get_groups().iter().any(alone) {
        data.set_focus(id);
    }
}

pub fn wire(window: &AppWindow) {
    let weak = window.as_weak();
    window.global::<ReviewData>().on_arrange(move |glide| arrange(&weak.unwrap(), glide));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(items: &[(usize, f32)], columns: usize) -> (Vec<(i32, f32)>, f32) {
        let items: Vec<_> = items.iter().map(|(span, height)| Item { span: *span, height: *height }).collect();
        let (places, height) = flow(&items, columns, 16.0);
        (places.iter().map(|p| (p.column, p.y)).collect(), height)
    }

    #[test]
    fn 左から順に並べる() {
        let one = (1, 100.0);
        assert_eq!(at(&[one, one, one], 2), (vec![(0, 0.0), (1, 0.0), (0, 116.0)], 216.0));
        assert_eq!(at(&[], 3), (vec![], 0.0));
    }

    #[test]
    fn 広いものは押した段に広げて横の空きに詰める() {
        let one = (1, 100.0);
        let (places, height) = at(&[one, (2, 216.0), one, one, one], 3);
        assert_eq!(places, [(0, 0.0), (1, 0.0), (0, 116.0), (0, 232.0), (1, 232.0)]);
        assert_eq!(height, 332.0);
    }

    #[test]
    fn 右の端のカードは左へ広げる() {
        let one = (1, 100.0);
        assert_eq!(at(&[one, one, (2, 216.0)], 3).0, [(0, 0.0), (0, 116.0), (1, 0.0)]);
    }

    #[test]
    fn 開いた束は同じ段のカードの上に出る() {
        let one = (1, 100.0);
        assert_eq!(at(&[one, (3, 300.0), one], 3).0, [(0, 316.0), (0, 0.0), (1, 316.0)]);
    }

    #[test]
    fn 開いた束は1列でも置ける() {
        assert_eq!(at(&[(1, 100.0), (2, 300.0)], 1), (vec![(0, 0.0), (0, 116.0)], 416.0));
    }
}
