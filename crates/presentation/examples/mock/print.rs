//! PDFの紙面の見本。金額は、損益計算書と貸借対照表の見本と同じになるようにする
use application::{
    AccountId, Date, EntryInput, Ledger, LineInput, Opening, Pages, Printer, Printout, Result, Sheet, Side,
};
use infrastructure::{PdfPrinter, SqliteLedger};
use presentation::ui::{self, AppWindow, PrintData, YearData};
use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::{cell::RefCell, rc::Rc, thread};

const YEAR: u16 = 2027;

/// 毎月の仕訳。日、摘要、取引先、借方、貸方、金額
const MONTHLY: [(u8, &str, &str, &str, &str, i64); 9] = [
    (5, "仕入れ", "みほん商店", "仕入", "普通預金", 25_000),
    (10, "文房具", "みほん文具", "消耗品費", "普通預金", 4_500),
    (12, "電車代", "", "旅費交通費", "普通預金", 3_000),
    (13, "電気代", "みほん電力", "水道光熱費", "普通預金", 5_000),
    (20, "携帯電話", "みほんモバイル", "通信費", "普通預金", 4_000),
    (25, "売上", "あおば商事", "普通預金", "売上", 200_000),
    (27, "家賃", "みどり不動産", "地代家賃", "普通預金", 40_000),
    (28, "専従者給与", "", "専従者給与", "普通預金", 50_000),
    (28, "生活費", "", "事業主貸", "普通預金", 50_000),
];

fn book() -> Result<Printout> {
    let mut ledger = Ledger::new(Box::new(SqliteLedger::in_memory()?));
    let accounts = ledger.all_accounts()?;
    let id = |name: &str| {
        let found = accounts.iter().find(|a| a.name.as_str() == name);
        Some(found.unwrap_or_else(|| panic!("見本の科目「{name}」がない")).id)
    };
    let item = |(name, yen): (&str, i64)| -> (Option<AccountId>, String) { (id(name), yen.to_string()) };
    let items = [("普通預金", 500_000), ("商品", 100_000), ("車両運搬具", 200_000), ("未払金", 30_000)];
    ledger.set_opening(&Opening { rev: None, year: YEAR, items: items.map(item).to_vec() })?;
    let mut enter = |date: String, summary: String, partner: &str, debit: &str, credit: &str, yen: i64| {
        let line = |side, name| LineInput { side, account_id: id(name), amount: yen.to_string() };
        let lines = vec![line(Side::Debit, debit), line(Side::Credit, credit)];
        ledger.register(YEAR, &EntryInput { date, summary, partner: partner.into(), lines }).map(|_| ())
    };
    enter("1/27".into(), "カード引き落とし".into(), "", "未払金", "普通預金", 12_000)?;
    for month in 1..=12 {
        for (day, summary, partner, debit, credit, yen) in MONTHLY {
            // 12月だけ、暖房で電気代が上がる
            let yen = if month == 12 && summary == "電気代" { 7_000 } else { yen };
            enter(format!("{month}/{day}"), format!("{summary} {month}月分"), partner, debit, credit, yen)?;
        }
    }
    for name in ["地代家賃", "水道光熱費"] {
        ledger.set_ratio(YEAR, id(name).expect("見本の科目"), "35")?;
    }
    ledger.set_stock(YEAR, "80000")?;
    ledger.printout(YEAR, Date::new(YEAR + 1, 1, 10)?)
}

#[derive(Default)]
struct Desk {
    printout: Option<Printout>,
    off: [bool; 4],
    pages: Option<Box<dyn Pages>>,
}

impl Desk {
    /// 選んだ表で、紙面を作り直す
    fn arrange(&mut self, window: &AppWindow) {
        let on: Vec<Sheet> = Sheet::ALL.into_iter().zip(self.off).filter(|(_, off)| !off).map(|(s, _)| s).collect();
        let printout = self.printout.as_ref().expect("開いてから選ぶ");
        // 本物と同じように、別のスレッドで作る。画面のスレッドでは、スタックが足りない
        let print = || PdfPrinter.print(printout, &on).expect("見本の紙面");
        self.pages = (!on.is_empty()).then(|| thread::scope(|s| s.spawn(print).join().expect("見本の紙面")));
        let (count, starts) = self.pages.as_ref().map_or((0, vec![]), |p| (p.count(), p.starts().to_vec()));
        let mut at = 0;
        let mut row = |(sheet, off): (Sheet, bool)| {
            let start = if off { None } else { starts.get(at).copied() };
            at += usize::from(!off);
            let end = starts.get(at).copied().unwrap_or(count) as i32;
            ui::Sheet { name: sheet.name().into(), on: !off, start: start.map_or(-1, |n| n as i32), end }
        };
        let rows: Vec<_> = Sheet::ALL.into_iter().zip(self.off).map(&mut row).collect();
        let data = window.global::<PrintData>();
        data.set_sheets(ModelRc::new(VecModel::from(rows)));
        data.set_pages(count as i32);
        data.set_version(data.get_version() + 1);
    }
}

pub fn wire(window: &AppWindow) {
    let data = window.global::<PrintData>();
    let desk = Rc::new(RefCell::new(Desk::default()));
    let weak = window.as_weak();
    data.on_ask_print(move || {
        let window = weak.unwrap();
        let data = window.global::<PrintData>();
        if window.global::<YearData>().get_behind() > 0 { data.set_printing(true) } else { data.invoke_print() }
    });
    let (weak, d) = (window.as_weak(), desk.clone());
    data.on_print(move || {
        let window = weak.unwrap();
        *d.borrow_mut() = Desk { printout: Some(book().expect("見本の帳簿")), ..Default::default() };
        d.borrow_mut().arrange(&window);
        window.global::<PrintData>().set_previewing(true);
    });
    let (weak, d) = (window.as_weak(), desk.clone());
    data.on_toggle(move |i| {
        d.borrow_mut().off[i as usize] ^= true;
        d.borrow_mut().arrange(&weak.unwrap());
    });
    data.on_picture(move |page, height, _| {
        let picture = desk.borrow().pages.as_ref().and_then(|p| p.picture(page as usize, height as u32));
        let Some(p) = picture else { return Image::default() };
        let pixels = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&p.pixels, p.width, p.height);
        Image::from_rgba8_premultiplied(pixels)
    });
    let weak = window.as_weak();
    data.on_close(move || weak.unwrap().global::<PrintData>().set_previewing(false));
}
