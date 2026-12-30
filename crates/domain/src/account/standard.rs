use super::{Kind, Place};

/// 1行に1つずつ、`名前 保存するときの印 科目名 読みがな 分類 決算書での場所 はじめから選ぶときに出すか`
macro_rules! standards {
    ($($id:ident $code:literal $name:literal $reading:literal $kind:ident $place:ident $shown:literal;)+) => {
        /// はじめからある勘定科目。名前も、決算書のどこに載るかも決まっている
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Standard { $(#[doc = $name] $id),+ }

        impl Standard {
            /// 並べる順
            pub const ALL: &[Self] = &[$(Self::$id),+];

            /// 保存するときの印
            pub fn code(self) -> &'static str {
                match self { $(Self::$id => $code),+ }
            }

            pub fn name(self) -> &'static str {
                match self { $(Self::$id => $name),+ }
            }

            /// 読みがな
            pub fn reading(self) -> &'static str {
                match self { $(Self::$id => $reading),+ }
            }

            pub fn kind(self) -> Kind {
                match self { $(Self::$id => Kind::$kind),+ }
            }

            pub fn place(self) -> Place {
                match self { $(Self::$id => Place::$place),+ }
            }

            /// はじめから、選ぶときに出すか
            pub fn shown(self) -> bool {
                match self { $(Self::$id => $shown),+ }
            }
        }
    };
}

standards! {
    Cash "cash" "現金" "げんきん" Asset Cash true;
    CheckingDeposit "checking_deposit" "当座預金" "とうざよきん" Asset CheckingDeposit false;
    TimeDeposit "time_deposit" "定期預金" "ていきよきん" Asset TimeDeposit false;
    Savings "savings" "普通預金" "ふつうよきん" Asset OtherDeposit true;
    NotesReceivable "notes_receivable" "受取手形" "うけとりてがた" Asset NotesReceivable false;
    Receivables "receivables" "売掛金" "うりかけきん" Asset Receivables true;
    Securities "securities" "有価証券" "ゆうかしょうけん" Asset Securities false;
    Prepaid "prepaid" "前払金" "まえばらいきん" Asset Prepaid true;
    LoansGiven "loans_given" "貸付金" "かしつけきん" Asset LoansGiven false;
    Stock "stock" "商品" "しょうひん" Asset Inventory false;
    Buildings "buildings" "建物" "たてもの" Asset Buildings false;
    BuildingFixtures "building_fixtures" "建物附属設備" "たてものふぞくせつび" Asset BuildingFixtures false;
    Machinery "machinery" "機械装置" "きかいそうち" Asset Machinery false;
    Vehicles "vehicles" "車両運搬具" "しゃりょううんぱんぐ" Asset Vehicles true;
    Tools "tools" "工具器具備品" "こうぐきぐびひん" Asset Tools true;
    Land "land" "土地" "とち" Asset Land false;
    StartupCosts "startup_costs" "開業費" "かいぎょうひ" Asset OwnAsset false;
    TaxPaid "tax_paid" "仮払消費税等" "かりばらいしょうひぜいとう" Asset OwnAsset false;
    TaxRefund "tax_refund" "未収消費税等" "みしゅうしょうひぜいとう" Asset OwnAsset false;
    OwnerDraw "owner_draw" "事業主貸" "じぎょうぬしかし" Asset OwnerDraw true;
    NotesPayable "notes_payable" "支払手形" "しはらいてがた" Liability NotesPayable false;
    TradePayable "trade_payable" "買掛金" "かいかけきん" Liability TradePayable true;
    Borrowings "borrowings" "借入金" "かりいれきん" Liability Borrowings true;
    Payable "payable" "未払金" "みばらいきん" Liability Payable true;
    Advances "advances" "前受金" "まえうけきん" Liability Advances true;
    Withheld "withheld" "預り金" "あずかりきん" Liability Withheld true;
    Reserve "reserve" "貸倒引当金" "かしだおれひきあてきん" Liability Reserve false;
    TaxReceived "tax_received" "仮受消費税等" "かりうけしょうひぜいとう" Liability OwnDebt false;
    TaxDue "tax_due" "未払消費税等" "みばらいしょうひぜいとう" Liability OwnDebt false;
    OwnerLoan "owner_loan" "事業主借" "じぎょうぬしかり" Equity OwnerLoan true;
    Capital "capital" "元入金" "もといれきん" Equity Capital true;
    Sales "sales" "売上" "うりあげ" Revenue Sales true;
    HomeUse "home_use" "家事消費等" "かじしょうひとう" Revenue Sales false;
    SideIncome "side_income" "雑収入" "ざつしゅうにゅう" Revenue Sales true;
    ReserveBack "reserve_back" "貸倒引当金戻入額" "かしだおれひきあてきんもどしいれがく" Revenue ReserveBack false;
    Purchases "purchases" "仕入" "しいれ" Expense Purchases true;
    Taxes "taxes" "租税公課" "そぜいこうか" Expense Taxes true;
    Packing "packing" "荷造運賃" "にづくりうんちん" Expense Packing true;
    Utilities "utilities" "水道光熱費" "すいどうこうねつひ" Expense Utilities true;
    Travel "travel" "旅費交通費" "りょひこうつうひ" Expense Travel true;
    Communication "communication" "通信費" "つうしんひ" Expense Communication true;
    Advertising "advertising" "広告宣伝費" "こうこくせんでんひ" Expense Advertising true;
    Entertainment "entertainment" "接待交際費" "せったいこうさいひ" Expense Entertainment true;
    Insurance "insurance" "損害保険料" "そんがいほけんりょう" Expense Insurance true;
    Repairs "repairs" "修繕費" "しゅうぜんひ" Expense Repairs true;
    Supplies "supplies" "消耗品費" "しょうもうひんひ" Expense Supplies true;
    Depreciation "depreciation" "減価償却費" "げんかしょうきゃくひ" Expense Depreciation true;
    Welfare "welfare" "福利厚生費" "ふくりこうせいひ" Expense Welfare true;
    Wages "wages" "給料賃金" "きゅうりょうちんぎん" Expense Wages false;
    Outsourcing "outsourcing" "外注工賃" "がいちゅうこうちん" Expense Outsourcing true;
    Interest "interest" "利子割引料" "りしわりびきりょう" Expense Interest true;
    Rent "rent" "地代家賃" "ちだいやちん" Expense Rent true;
    BadDebts "bad_debts" "貸倒金" "かしだおれきん" Expense BadDebts false;
    Miscellaneous "miscellaneous" "雑費" "ざっぴ" Expense Miscellaneous true;
    MembershipFees "membership_fees" "諸会費" "しょかいひ" Expense OwnCost true;
    OpeningStock "opening_stock" "期首商品棚卸高" "きしゅしょうひんたなおろしだか" Expense OpeningStock false;
    ClosingStock "closing_stock" "期末商品棚卸高" "きまつしょうひんたなおろしだか" Expense ClosingStock false;
    Family "family" "専従者給与" "せんじゅうしゃきゅうよ" Expense Family false;
    ReserveIn "reserve_in" "貸倒引当金繰入額" "かしだおれひきあてきんくりいれがく" Expense ReserveIn false;
}

impl Standard {
    /// 保存した印から戻す
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| s.code() == code)
    }

    /// 事業主貸か事業主借か。事業のお金ではない出入りに使う
    pub fn is_owner(self) -> bool {
        matches!(self, Self::OwnerDraw | Self::OwnerLoan)
    }

    /// 自動の仕訳だけが使う科目か。人やAIには選ばせない
    pub fn is_auto(self) -> bool {
        matches!(self, Self::OpeningStock | Self::ClosingStock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AccountName, Statement};
    use std::collections::BTreeSet;

    #[test]
    fn every_account_is_complete() {
        for s in Standard::ALL {
            assert_eq!(Standard::from_code(s.code()), Some(*s));
            assert_eq!(AccountName::new(s.name()).unwrap().as_str(), s.name());
            assert!(!s.reading().is_empty());
            assert_eq!(s.place().statement() == Statement::Profit, s.kind().in_profit(), "{}", s.name());
        }
        assert_eq!(Standard::ALL.iter().map(|s| s.name()).collect::<BTreeSet<_>>().len(), Standard::ALL.len());
        assert_eq!(Standard::from_code("x"), None);
    }
}
