use super::Section;
use crate::Place;

/// 用紙の1行。使っていなければ0円
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormRow {
    pub name: String,
    pub opening: i64,
    pub amount: i64,
}

/// 用紙の1つの部分。使っていない行も載せる
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormPart {
    pub opening: i64,
    pub amount: i64,
    pub rows: Vec<FormRow>,
}

impl FormPart {
    /// `name` は、用紙の部分の名前。経費、資産の部など
    pub(super) fn new(name: &str, section: &Section, places: &[Place]) -> Self {
        let lines = places.iter().filter(|p| p.section.as_deref() == Some(name)).filter_map(|p| p.name.as_deref());
        let row = |line: &str| {
            let items = section.items.iter().filter(|i| i.line.as_deref() == Some(line));
            let (opening, amount) = items.fold((0, 0), |(o, a), i| (o + i.opening, a + i.amount));
            FormRow { name: line.into(), opening, amount }
        };
        let mut rows: Vec<_> = lines.map(row).collect();
        // 用紙に行のない科目は、空いている行に自分で書くものなので、最後に足す
        let own = section.items.iter().filter(|i| i.line.is_none());
        rows.extend(own.map(|i| FormRow { name: i.name.clone(), opening: i.opening, amount: i.amount }));
        Self { opening: section.opening, amount: section.amount, rows }
    }
}
