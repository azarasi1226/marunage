use crate::Store;

/// AIが使う機能の入り口。読むことと案を出すことだけができ、帳簿は変えられない
pub struct Assistant {
    pub(crate) store: Box<dyn Store>,
    pub(crate) name: String,
}

impl Assistant {
    /// `name` は、案を作ったAIの名前として残る
    pub fn new(store: Box<dyn Store>, name: &str) -> Self {
        Self { store, name: name.to_owned() }
    }
}
