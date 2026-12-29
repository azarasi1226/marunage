use crate::ids::id;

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
