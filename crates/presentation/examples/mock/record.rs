//! 変更の記録の見本。
use presentation::ui::*;
use slint::{ComponentHandle, ModelRc, VecModel};

pub fn fill(window: &AppWindow) {
    let record = |at: &str, action: &str, name: &str, note: &str, edits: &[[&str; 3]]| {
        let edit = |[label, before, after]: &[&str; 3]| Edit {
            label: (*label).into(),
            before: (*before).into(),
            after: (*after).into(),
        };
        Record {
            at: at.into(),
            action: action.into(),
            name: name.into(),
            note: note.into(),
            edits: ModelRc::new(VecModel::from_iter(edits.iter().map(edit))),
        }
    };
    let list = [
        record(
            "6/12 14:03",
            "消した",
            "電気代 3月分",
            "No.28",
            &[["日付", "3/27", ""], ["借方", "水道光熱費", ""], ["貸方", "普通預金", ""], ["金額", "8,200円", ""]],
        ),
        record("6/10 09:41", "直した", "サーバー代 5月分", "No.45", &[["金額", "1,000円", "1,200円"]]),
        record(
            "6/10 09:38",
            "直した",
            "打ち合わせ",
            "No.41",
            &[["借方", "会議費", "接待交際費"], ["貸方", "普通預金", "事業主借"], ["取引先", "なし", "みほん喫茶"]],
        ),
        record("5/8 20:15", "直した", "水道光熱費", "家事按分", &[["割合", "30%", "40%"]]),
        record("4/2 18:22", "元に戻した", "切手", "No.19", &[["金額", "840円", ""]]),
        record("4/2 18:22", "消した", "切手", "No.19", &[["金額", "840円", ""]]),
        record("1/6 11:20", "直した", "普通預金", "開始残高", &[["金額", "480,000円", "500,000円"]]),
    ];
    window.global::<BooksData>().set_records(ModelRc::new(VecModel::from_iter(list)));
}
