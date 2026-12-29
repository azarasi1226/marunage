//! 番号。同じ整数でも、違うものの番号を取り違えないように、別の型にする。

/// 番号の型を作る。1から始まる
macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(i64);

        impl $name {
            /// 1より小さければ `None`
            pub fn new(n: i64) -> Option<Self> {
                (n > 0).then_some(Self(n))
            }

            pub fn get(self) -> i64 {
                self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

id!(
    /// 科目の番号
    AccountId
);
id!(
    /// 仕訳の番号。使い回さない
    EntryNo
);
id!(
    /// 仕訳の版。直すたびに1つ増える
    Rev
);

impl Rev {
    pub const FIRST: Self = Self(1);

    pub fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

/// テストで使う番号
#[cfg(test)]
pub(crate) mod sample {
    use super::*;

    pub fn account(n: i64) -> AccountId {
        AccountId::new(n).unwrap()
    }
    pub fn no(n: i64) -> EntryNo {
        EntryNo::new(n).unwrap()
    }
}
