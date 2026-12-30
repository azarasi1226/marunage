/// 決算書の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statement {
    /// 損益計算書
    Profit,
    /// 貸借対照表
    Balance,
}

/// 決算書の用紙の、見出しの付いた部分
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// 売上原価
    Goods,
    /// 経費
    Costs,
    /// 資産の部
    Assets,
    /// 負債の部
    Debts,
    /// 資本の部
    Capital,
}

impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Self::Goods => "売上原価",
            Self::Costs => "経費",
            Self::Assets => "資産の部",
            Self::Debts => "負債の部",
            Self::Capital => "資本の部",
        }
    }
}

/// 1行に1つずつ、`名前 保存するときの印 用紙での名前 用紙の部分`
macro_rules! places {
    ($($id:ident $code:literal $label:literal $part:expr;)+) => {
        /// 青色申告決算書(一般用)で、科目を載せる場所。科目は必ずどれか1つに載る
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Place { $(#[doc = $label] $id),+ }

        impl Place {
            /// 用紙の順
            pub const ALL: &[Self] = &[$(Self::$id),+];

            /// 保存するときの印
            pub fn code(self) -> &'static str {
                match self { $(Self::$id => $code),+ }
            }

            fn label(self) -> &'static str {
                match self { $(Self::$id => $label),+ }
            }

            /// 用紙のどの部分か。どの部分にも入らない行なら `None`
            pub fn part(self) -> Option<Part> {
                match self { $(Self::$id => $part),+ }
            }
        }
    };
}

places! {
    Sales "sales" "売上(収入)金額" None;
    OpeningStock "opening_stock" "期首商品棚卸高" Some(Part::Goods);
    Purchases "purchases" "仕入金額" Some(Part::Goods);
    ClosingStock "closing_stock" "期末商品棚卸高" Some(Part::Goods);
    OwnCost "own_cost" "経費に、科目の名前のまま載せる" Some(Part::Costs);
    Taxes "taxes" "租税公課" Some(Part::Costs);
    Packing "packing" "荷造運賃" Some(Part::Costs);
    Utilities "utilities" "水道光熱費" Some(Part::Costs);
    Travel "travel" "旅費交通費" Some(Part::Costs);
    Communication "communication" "通信費" Some(Part::Costs);
    Advertising "advertising" "広告宣伝費" Some(Part::Costs);
    Entertainment "entertainment" "接待交際費" Some(Part::Costs);
    Insurance "insurance" "損害保険料" Some(Part::Costs);
    Repairs "repairs" "修繕費" Some(Part::Costs);
    Supplies "supplies" "消耗品費" Some(Part::Costs);
    Depreciation "depreciation" "減価償却費" Some(Part::Costs);
    Welfare "welfare" "福利厚生費" Some(Part::Costs);
    Wages "wages" "給料賃金" Some(Part::Costs);
    Outsourcing "outsourcing" "外注工賃" Some(Part::Costs);
    Interest "interest" "利子割引料" Some(Part::Costs);
    Rent "rent" "地代家賃" Some(Part::Costs);
    BadDebts "bad_debts" "貸倒金" Some(Part::Costs);
    Miscellaneous "miscellaneous" "雑費" Some(Part::Costs);
    ReserveBack "reserve_back" "貸倒引当金の繰戻額" None;
    Family "family" "専従者給与" None;
    ReserveIn "reserve_in" "貸倒引当金の繰入額" None;
    OwnAsset "own_asset" "資産の部に、科目の名前のまま載せる" Some(Part::Assets);
    Cash "cash" "現金" Some(Part::Assets);
    CheckingDeposit "checking_deposit" "当座預金" Some(Part::Assets);
    TimeDeposit "time_deposit" "定期預金" Some(Part::Assets);
    OtherDeposit "other_deposit" "その他の預金" Some(Part::Assets);
    NotesReceivable "notes_receivable" "受取手形" Some(Part::Assets);
    Receivables "receivables" "売掛金" Some(Part::Assets);
    Securities "securities" "有価証券" Some(Part::Assets);
    Inventory "inventory" "棚卸資産" Some(Part::Assets);
    Prepaid "prepaid" "前払金" Some(Part::Assets);
    LoansGiven "loans_given" "貸付金" Some(Part::Assets);
    Buildings "buildings" "建物" Some(Part::Assets);
    BuildingFixtures "building_fixtures" "建物附属設備" Some(Part::Assets);
    Machinery "machinery" "機械装置" Some(Part::Assets);
    Vehicles "vehicles" "車両運搬具" Some(Part::Assets);
    Tools "tools" "工具 器具 備品" Some(Part::Assets);
    Land "land" "土地" Some(Part::Assets);
    OwnerDraw "owner_draw" "事業主貸" Some(Part::Assets);
    OwnDebt "own_debt" "負債の部に、科目の名前のまま載せる" Some(Part::Debts);
    NotesPayable "notes_payable" "支払手形" Some(Part::Debts);
    TradePayable "trade_payable" "買掛金" Some(Part::Debts);
    Borrowings "borrowings" "借入金" Some(Part::Debts);
    Payable "payable" "未払金" Some(Part::Debts);
    Advances "advances" "前受金" Some(Part::Debts);
    Withheld "withheld" "預り金" Some(Part::Debts);
    Reserve "reserve" "貸倒引当金" Some(Part::Debts);
    OwnerLoan "owner_loan" "事業主借" Some(Part::Capital);
    Capital "capital" "元入金" Some(Part::Capital);
}

impl Place {
    /// 保存した印から戻す
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| p.code() == code)
    }

    /// 用紙の行の名前。用紙に行がなく、科目の名前のまま載せるなら `None`
    pub fn name(self) -> Option<&'static str> {
        (!matches!(self, Self::OwnCost | Self::OwnAsset | Self::OwnDebt)).then(|| self.label())
    }

    pub fn statement(self) -> Statement {
        match self.part() {
            Some(Part::Assets | Part::Debts | Part::Capital) => Statement::Balance,
            Some(Part::Goods | Part::Costs) | None => Statement::Profit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_come_back() {
        for p in Place::ALL {
            assert_eq!(Place::from_code(p.code()), Some(*p));
        }
        assert_eq!(Place::from_code("x"), None);
    }
}
