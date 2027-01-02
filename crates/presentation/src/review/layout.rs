//! 承認待ちのカードの並べ方。同じものを束ね、開いた束と直しているカードの場所を取る。
use crate::ui::{AppWindow, Before, Bundle, Card, CardLine, CardSide, Group, Need, Place, PurseHead, ReviewData};
use crate::{list, yen};
use application::Purse;
use slint::{ComponentHandle, Model, ModelRc};

/// カードの間。ui/review.slint の gap と合わせる
const GAP: f32 = 28.0;
/// 開いた束の中のカードの間
const INNER_GAP: f32 = 20.0;
const FOOT: f32 = 16.0;
/// 小見出しの高さと、その下のカードとの間
const PART: f32 = 32.0;
const UNDER: f32 = 12.0;

/// 「確認が必要」の小見出し
fn part(purse: Purse, count: i32, unknown: i32) -> PurseHead {
    let title = match purse {
        Purse::Business => "事業の現金・口座・カード",
        Purse::Own => "個人の財布・口座・カード",
    };
    PurseHead { title: title.into(), own: purse == Purse::Own, count, unknown, y: 0.0 }
}

/// 「確認が必要」に並べる束
pub struct Asking {
    pub purse: Purse,
    /// 科目が不明の件数
    pub unknown: i32,
    pub bundle: Bundle,
}

/// 下書きの件数。同じ領収書と思われるものは、1枚のカードでも枚数を数える
pub fn count(b: &Bundle) -> i32 {
    b.count.max(b.face.copies)
}

/// 束を、どこのお金が動いたかで分けて、小見出しを付ける
pub fn split(mut asking: Vec<Asking>) -> (Vec<PurseHead>, Vec<Bundle>) {
    asking.sort_by_key(|a| a.purse);
    let mut purses: Vec<Purse> = asking.iter().map(|a| a.purse).collect();
    purses.dedup();
    let sum = |purse: &Purse, n: fn(&Asking) -> i32| asking.iter().filter(|a| a.purse == *purse).map(n).sum();
    let parts = purses.iter().map(|p| part(*p, sum(p, |a| count(&a.bundle)), sum(p, |a| a.unknown))).collect();
    let at = |purse| purses.iter().position(|p| *p == purse).map_or(-1, |i| i as i32);
    (parts, asking.into_iter().map(|a| Bundle { part: at(a.purse), ..a.bundle }).collect())
}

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

/// どれも横2枚分なら、2列を1列とみなして置く。同じ段に、組がいくつか並ぶ
fn place(items: &[Item], columns: usize, gap: f32) -> (Vec<Place>, f32) {
    if columns < 2 || items.iter().any(|i| i.span < 2) {
        return flow(items, columns, gap);
    }
    let halves: Vec<Item> = items.iter().map(|i| Item { span: i.span / 2, height: i.height }).collect();
    let (places, height) = flow(&halves, columns / 2, gap);
    (places.into_iter().map(|p| Place { column: p.column * 2, span: p.span * 2, ..p }).collect(), height)
}

/// カードに出す借方か貸方。`own` と `other` は、科目の名前と金額。変更なら、もう一方のカードと違う行に色を付ける
pub fn card_side(own: &[(String, i64)], other: Option<&[(String, i64)]>, unknown: bool) -> CardSide {
    let same = |l: &&(String, i64)| {
        // 科目が1つなら金額を書かないので、名前だけを比べる
        other.is_none_or(|other| other.iter().any(|o| o.0 == l.0 && (own.len() == 1 || o.1 == l.1)))
    };
    let names = |lines: &[&(String, i64)]| lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join("\n").into();
    let amounts = |lines: &[&(String, i64)]| {
        // 空いた金額は、帯が済んでから聞く
        let amount = |l: &&(String, i64)| if l.1 == 0 { "不明".into() } else { yen(l.1).to_string() };
        let all = lines.iter().map(amount).collect::<Vec<_>>().join("\n");
        if own.len() > 1 { all.into() } else { "".into() }
    };
    let (kept, changed): (Vec<_>, Vec<_>) = own.iter().partition(same);
    CardSide {
        names: names(&own.iter().collect::<Vec<_>>()),
        same: names(&kept),
        same_amounts: amounts(&kept),
        changed: names(&changed),
        changed_amounts: amounts(&changed),
        unknown,
        ..Default::default()
    }
}

/// 科目のほかに変わる所があるか
fn differs(card: &Card) -> bool {
    let old = &card.old;
    (&card.name, &card.partner, &card.date, &card.amount) != (&old.name, &old.partner, &old.date, &old.amount)
}

/// 理由の文の高さ。`width` は、カードがいちばん狭いときの、文字を置ける幅。多めに見積もる
fn reason_height(reason: &str, width: f32) -> f32 {
    let wide: f32 = reason.chars().map(|c| if c.is_ascii() { 8.5 } else { 14.0 }).sum();
    // 行の終わりには、次の文字が入らない分の空きができる
    let lines = (wide / (width - 28.0)).ceil();
    if reason.is_empty() { 0.0 } else { lines * 20.0 + 12.0 }
}

/// 理由の帯の高さ。登録済みかもしれない仕訳が2件以上なら、4件まで下に並べる。ui/review.slint と合わせる
fn band(twins: usize) -> f32 {
    if twins > 1 { 42.0 + twins.min(4) as f32 * 26.0 } else { 36.0 }
}

/// カードの高さ。束の中のカードは、科目を出さない
fn height(card: &Card, many: bool, inside: bool) -> f32 {
    let lines = |s: &CardSide| {
        let count = |names: &str| if names.is_empty() { 0.0 } else { names.split('\n').count() as f32 * 20.0 };
        let changed = if s.changed.is_empty() { 0.0 } else { 7.0 };
        count(&s.same) + count(&s.changed) + changed
    };
    let old = [&card.old.debit, &card.old.credit].into_iter().filter(|_| card.paired).map(lines);
    let rows = |s: &CardSide| {
        let tall = |l: CardLine| if l.no_account || l.no_amount { 34.0 } else { 22.0 };
        s.lines.iter().map(tall).sum::<f32>() + s.lines.row_count().saturating_sub(1) as f32 * 3.0
    };
    let new = [&card.debit, &card.credit].into_iter().map(|s| match s.lines.row_count() {
        _ if s.unknown => 34.0,
        0 => lines(s),
        _ => rows(s),
    });
    let body = new.chain(old).fold(20.0, f32::max);
    let days = if many { 32.0 } else { 0.0 };
    let named = !card.partner.is_empty() || card.paired && !card.old.partner.is_empty();
    let partner = if named { 22.0 } else { 0.0 };
    // 理由の帯とボタン
    let special = [Need::Twin, Need::Copies, Need::Alien, Need::Fix].contains(&card.need);
    let band = if special { band(card.twins.row_count()) } else { 0.0 };
    let buttons = if card.kind == 3 || special || card.own { 42.0 } else { 0.0 };
    let field = if card.no_date || card.no_summary { 8.0 } else { 0.0 };
    let wrong = if card.wrong.is_empty() { 0.0 } else { 22.0 };
    let reason = reason_height(&card.reason, if inside { 228.0 } else { 360.0 });
    days + partner + band + buttons + field + wrong + reason + if inside { 92.0 } else { 136.0 + body }
}

/// 変更の、台の余白と、狭いときに縦に並べる2枚の間。ui/review.slint と合わせる
const TRAY: f32 = 14.0;
const DOWN: f32 = 36.0;

/// 台も入れた高さと、横に何枚分か。変更は、前と後の2枚を1つの台にのせる
fn size(card: &Card, many: bool, inside: bool, columns: usize) -> Item {
    let one = height(card, many, inside);
    let pile = if many { 10.0 } else { 0.0 };
    match card.paired {
        false => Item { span: 1, height: one },
        true if columns < 2 => Item { span: 2, height: 2.0 * (one + pile + TRAY) + DOWN },
        true => Item { span: 2, height: one + pile + 2.0 * TRAY },
    }
}

/// 束の表に出すカード。1件だけなら、そのカードのまま。名前と金額は、後と前
fn face([name, old_name]: [&str; 2], cards: &[Card], amounts: &[[i64; 2]]) -> Card {
    let first = cards[0].clone();
    if cards.len() == 1 {
        return first;
    }
    let days = |date: fn(&Card) -> &str| {
        let days: Vec<_> = cards.iter().map(date).filter(|d| !d.is_empty()).collect();
        match (days.first(), days.last()) {
            (Some(from), Some(to)) if from != to => format!("{from}〜{to}"),
            (from, _) => from.copied().unwrap_or_default().into(),
        }
    };
    let total = |i: usize| match amounts.iter().map(|a| a[i]).sum() {
        0 => "金額が不明".into(),
        total => format!("{}円", yen(total)),
    };
    let side = |s: CardSide| CardSide { same_amounts: "".into(), changed_amounts: "".into(), ..s };
    // 取引先は、全部同じときだけ束の表に出す
    let partner = |of: fn(&Card) -> &slint::SharedString| {
        let first = of(&cards[0]);
        if cards.iter().all(|c| of(c) == first) { first.clone() } else { "".into() }
    };
    Card {
        name: name.into(),
        partner: partner(|c| &c.partner),
        date: days(|c| &c.date).into(),
        amount: total(0).into(),
        old: Before {
            name: old_name.into(),
            partner: partner(|c| &c.old.partner),
            date: days(|c| &c.old.date).into(),
            amount: total(1).into(),
            debit: side(first.old.debit),
            credit: side(first.old.credit),
        },
        twins: ModelRc::default(),
        wrong: "".into(),
        reason: if cards.iter().all(|c| c.reason == first.reason) { first.reason.clone() } else { "".into() },
        papers: ModelRc::default(),
        checked: cards.iter().all(|c| c.checked),
        debit: side(first.debit),
        credit: side(first.credit),
        ..first
    }
}

/// 同じ科目で、同じ理由で並ぶカードを束ねる。`cards` は日付の順に1件以上。`amounts` はその金額
/// 名前と金額は、後と前
pub fn bundle(names: [&str; 2], reason: &str, simple: bool, mut cards: Vec<Card>, amounts: &[[i64; 2]]) -> Bundle {
    let [name, old_name] = names;
    let face = face(names, &cards, amounts);
    if cards.len() > 1 {
        for c in &mut cards {
            // 科目が変わることは束の上に出るので、ほかに変わる所がなければ1枚で出す
            c.paired &= differs(c);
            if !face.partner.is_empty() && (!c.paired || face.partner == face.old.partner) {
                (c.partner, c.old.partner) = ("".into(), "".into());
            }
        }
    }
    let [debit, credit] = [(&face.debit, &face.old.debit), (&face.credit, &face.old.credit)]
        .map(|(new, old)| format!("{}<{}", new.names, old.names));
    Bundle {
        part: -1,
        key: format!("{} {:?} {} {name}<{old_name} {debit} {credit}", face.kind, face.need, face.alert).into(),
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
    let item = |card: &Card, inside: bool, columns: usize| {
        if card.id == editing { Item { span: 2, height: editor } } else { size(card, false, inside, columns) }
    };
    let is_open = |b: &Bundle| b.count > 1 && b.key == open;
    let calm = |g: &Group| {
        let one = g.bundles.row_data(0).filter(|_| g.bundles.row_count() == 1);
        one.is_some_and(|b| !is_open(&b) && !(b.count == 1 && b.face.id == editing))
    };
    // 変更と削除が1つずつなら、横に並べる。変更は2枚を並べるので、広いときだけ
    let pair = columns > 3 && groups.len() == 4 && calm(&groups[2]) && calm(&groups[3]);
    let arrange = |(i, g): (usize, Group)| {
        let columns = if pair && i >= 2 { columns / 2 } else { columns };
        let mut bundles: Vec<Bundle> = g.bundles.iter().collect();
        let mut items = vec![];
        for b in &mut bundles {
            b.open = is_open(b);
            if !b.open {
                items.push(if b.count == 1 {
                    item(&b.face, false, columns)
                } else {
                    size(&b.face, true, false, columns)
                });
                continue;
            }
            let cards: Vec<Card> = b.cards.iter().collect();
            let (places, inner) = place(
                &cards.iter().map(|c| item(c, true, inner_columns)).collect::<Vec<_>>(),
                inner_columns,
                INNER_GAP,
            );
            b.cards = list(cards.into_iter().zip(places).map(|(c, place)| Card { place, ..c }));
            // 1列しかなくても、開いた束として置く
            items.push(Item { span: columns.max(2), height: head + inner + FOOT });
        }
        let mut parts: Vec<PurseHead> = g.parts.iter().collect();
        let mut height = 0.0;
        // 小見出しごとに並べて、縦につなぐ
        let mut items = items.into_iter();
        for row in bundles.chunk_by_mut(|a, b| a.part == b.part) {
            let items: Vec<Item> = items.by_ref().take(row.len()).collect();
            if height > 0.0 {
                height += GAP;
            }
            if let Some(part) = parts.get_mut(row[0].part as usize) {
                part.y = height;
                height += PART + UNDER;
            }
            let (places, tall) = place(&items, columns, GAP);
            row.iter_mut().zip(places).for_each(|(b, p)| b.place = Place { y: p.y + height, ..p });
            height += tall;
        }
        Group { height, pair, parts: list(parts), bundles: list(bundles), ..g }
    };
    let mut groups: Vec<Group> = groups.into_iter().enumerate().map(arrange).collect();
    if pair {
        let tall = groups[2].height.max(groups[3].height);
        groups[2..].iter_mut().for_each(|g| g.height = tall);
    }
    groups
}

/// 行の数が同じなら、前の並びに書き込む。作り直すと、次に打とうとした欄からカーソルが外れる
fn keep_lines(old: &CardSide, new: CardSide) -> CardSide {
    let accounts = if old.accounts.iter().eq(new.accounts.iter()) { old.accounts.clone() } else { new.accounts };
    let lines = if old.lines.row_count() == new.lines.row_count() {
        for (i, line) in new.lines.iter().enumerate() {
            if old.lines.row_data(i).as_ref() != Some(&line) {
                old.lines.set_row_data(i, line);
            }
        }
        old.lines.clone()
    } else {
        new.lines
    };
    CardSide { accounts, lines, ..new }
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
            let old = was.bundles.row_data(n).unwrap_or_default();
            let keep = |old: &Card, new: Card| Card {
                debit: keep_lines(&old.debit, new.debit),
                credit: keep_lines(&old.credit, new.credit),
                ..new
            };
            for (i, c) in b.cards.iter().enumerate() {
                put(&old.cards, i, keep(&old.cards.row_data(i).unwrap_or_default(), c));
            }
            let face = keep(&old.face, b.face);
            put(&was.bundles, n, Bundle { cards: old.cards, face, ..b });
        }
        let same = was.parts.iter().eq(new.parts.iter());
        let parts = if same { was.parts } else { new.parts };
        put(&old, i, Group { bundles: was.bundles, parts, ..new });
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
    fn 変更の組は同じ段にいくつか並ぶ() {
        let pairs: Vec<_> = (0..3).map(|_| Item { span: 2, height: 100.0 }).collect();
        let at = |columns| {
            let (places, height) = place(&pairs, columns, 16.0);
            (places.iter().map(|p| (p.column, p.y, p.span)).collect::<Vec<_>>(), height)
        };
        assert_eq!(at(4), (vec![(0, 0.0, 2), (2, 0.0, 2), (0, 116.0, 2)], 216.0));
        assert_eq!(at(3), (vec![(0, 0.0, 2), (0, 116.0, 2), (0, 232.0, 2)], 332.0));
    }

    #[test]
    fn 理由が長いほど高くする() {
        assert_eq!(reason_height("", 360.0), 0.0);
        assert_eq!(reason_height("同じ支払いが2件ある", 360.0), 32.0);
        assert_eq!(reason_height(&"あ".repeat(100), 360.0), 112.0);
    }

    #[test]
    fn 登録済みかもしれない仕訳は4件まで高くする() {
        assert_eq!([0, 1, 2, 4, 5, 20].map(band), [36.0, 36.0, 94.0, 146.0, 146.0, 146.0]);
    }

    #[test]
    fn 変わった科目だけに色を付ける() {
        let lines = |of: &[(&str, i64)]| of.iter().map(|l| (l.0.to_owned(), l.1)).collect::<Vec<_>>();
        let side = |own: &[(&str, i64)], other: &[(&str, i64)]| {
            let s = card_side(&lines(own), Some(&lines(other)), false);
            [s.same, s.same_amounts, s.changed, s.changed_amounts].map(String::from)
        };
        let (old, new) = ([("普通預金", 5280), ("仕入", 1)], [("普通預金", 5280)]);
        assert_eq!(side(&old, &new), ["普通預金", "5,280", "仕入", "1"]);
        assert_eq!(side(&new, &old), ["普通預金", "", "", ""]);
        assert_eq!(side(&[("普通預金", 5000)], &new), ["普通預金", "", "", ""]);
        assert_eq!(side(&[("未払金", 5280)], &new), ["", "", "未払金", ""]);
    }

    #[test]
    fn お金の出どころごとに小見出しを付ける() {
        let one = |id| bundle(["a", ""], "", true, vec![Card { id, ..Default::default() }], &[[0, 0]]);
        let of = |purse, unknown, id| Asking { purse, unknown, bundle: one(id) };
        let mut copies = of(Purse::Own, 0, 4);
        copies.bundle.face.copies = 3;
        let (parts, bundles) = split(vec![of(Purse::Own, 1, 1), of(Purse::Business, 0, 2), copies]);
        let order: Vec<_> = bundles.iter().map(|b| (b.face.id, b.part)).collect();
        assert_eq!(order, [(2, 0), (1, 1), (4, 1)]);
        let parts: Vec<_> = parts.iter().map(|p| (p.own, p.count, p.unknown)).collect();
        assert_eq!(parts, [(false, 1, 0), (true, 4, 1)]);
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
