use super::BusinessRatio;
use crate::AccountId;

/// 科目の番号と、仕事で使う割合
pub type Ratio = (AccountId, BusinessRatio);
