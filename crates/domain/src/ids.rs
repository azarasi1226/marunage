//! 番号。同じ整数でも、違うものの番号を取り違えないように、別の型にする。

/// 番号の型を作る。1から始まる。型そのものは、集約のフォルダに置く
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

pub(crate) use id;

/// テストで使う番号
#[cfg(test)]
pub(crate) mod sample {
    use crate::{AccountId, EntryNo};

    pub fn account(n: i64) -> AccountId {
        AccountId::new(n).unwrap()
    }
    pub fn no(n: i64) -> EntryNo {
        EntryNo::new(n).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use crate::EntryNo;

    #[test]
    fn numbers_start_from_one() {
        assert_eq!([0, -1].map(EntryNo::new), [None, None]);
        assert_eq!(EntryNo::new(1).unwrap().get(), 1);
    }
}
