//! 画面から呼ぶ窓口。保存先をユースケースに渡すだけで、処理は書かない。
//! 機能の説明は、同じ名前のファイルにある。
use crate::{
    Accent, Account, AccountId, AccountInput, Backup, Books, Change, ChatSummary, ChatView, ChosenAi, Date, Double,
    Draft, DraftSet, EntryInput, EntryNo, EntryView, Filter, Found, Glance, Kind, Message, Mistakes, Month, Opening,
    Posting, Printout, Prompt, Ratio, ReadJob, Recorded, Recurring, RecurringKey, Recurrings, Result, Rev, SortJob,
    Sorted, Source, SourceFile, SourceView, Spot, Store, Theme, Typo, account, ai, backup, chat, closing, draft, entry,
    mistake, opening, ratio, recurring, report, source, stock, sync, theme,
};
use std::{
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

/// 人が使う機能の入り口。下書きの承認はここにだけある
pub struct Ledger {
    store: Box<dyn Store>,
}

impl Ledger {
    pub fn new(store: Box<dyn Store>) -> Self {
        Self { store }
    }

    // 勘定科目

    pub fn accounts(&self) -> Result<Vec<Account>> {
        account::accounts(&*self.store)
    }

    pub fn add_account(&mut self, kind: Kind, input: &AccountInput) -> Result<AccountId> {
        account::add_account(&mut *self.store, kind, input)
    }

    pub fn all_accounts(&self) -> Result<Vec<Account>> {
        account::all_accounts(&*self.store)
    }

    pub fn change_account(&mut self, id: AccountId, input: &AccountInput) -> Result<()> {
        account::change_account(&mut *self.store, id, input)
    }

    pub fn delete_account(&mut self, id: AccountId) -> Result<()> {
        account::delete_account(&mut *self.store, id)
    }

    pub fn find_accounts(&self, text: &str) -> Result<Vec<Account>> {
        account::find_accounts(&*self.store, text)
    }

    pub fn show_account(&mut self, id: AccountId) -> Result<()> {
        account::show_account(&mut *self.store, id)
    }

    // バックアップ

    pub fn auto_backup(&self) -> Result<bool> {
        backup::auto_backup(&*self.store)
    }

    pub fn backup_folder(&self) -> Result<PathBuf> {
        backup::backup_folder(&*self.store)
    }

    pub fn backups(&self) -> Result<Vec<Backup>> {
        backup::backups(&*self.store)
    }

    pub fn backup_at(&self, file: &Path) -> Option<Backup> {
        self.store.backup_at(file)
    }

    pub fn glance(&self, file: &Path) -> Result<(Glance, Glance)> {
        backup::glance(&*self.store, file)
    }

    pub fn restore_backup(&mut self, file: &Path) -> Result<()> {
        backup::restore_backup(&mut *self.store, file)
    }

    pub fn save_backup(&self) -> Result<()> {
        backup::save_backup(&*self.store)
    }

    pub fn set_backup_folder(&mut self, folder: &Path) -> Result<()> {
        backup::set_backup_folder(&mut *self.store, folder)
    }

    // チャット

    pub fn chats(&self, year: u16) -> Result<Vec<ChatSummary>> {
        chat::chats(&*self.store, year)
    }

    pub fn open_chat(&self, id: i64) -> Result<ChatView> {
        chat::open_chat(&*self.store, id)
    }

    pub fn ask_ai(&mut self, chat: Option<i64>, text: &str, year: u16, today: Date) -> Result<(i64, Prompt)> {
        chat::ask_ai(&mut *self.store, chat, text, year, today)
    }

    pub fn hear_ai(&mut self, chat: i64, message: Message) -> Result<()> {
        chat::hear_ai(&mut *self.store, chat, message)
    }

    pub fn rename_chat(&mut self, chat: i64, title: &str) -> Result<()> {
        chat::rename_chat(&mut *self.store, chat, title)
    }

    pub fn remove_chat(&mut self, chat: i64) -> Result<()> {
        chat::remove_chat(&mut *self.store, chat)
    }

    // 年の締め

    pub fn close(&mut self, year: u16, today: Date) -> Result<()> {
        closing::close(&mut *self.store, year, today)
    }

    pub fn closed_through(&self) -> Result<Option<u16>> {
        closing::closed_through(&*self.store)
    }

    pub fn closing_changes(&self, year: u16) -> Result<Vec<Change>> {
        closing::closing_changes(&*self.store, year)
    }

    pub fn next_to_close(&self) -> Result<Option<u16>> {
        closing::next_to_close(&*self.store)
    }

    pub fn reopen(&mut self, year: u16) -> Result<Vec<u16>> {
        closing::reopen(&mut *self.store, year)
    }

    // 下書き

    pub fn approve(&mut self, seen: &[&Draft]) -> Result<Vec<Recorded>> {
        draft::approve(&mut *self.store, seen)
    }

    pub fn choose_account(&mut self, seen: &[&Draft], spot: Spot, account_id: AccountId) -> Result<()> {
        draft::choose_account(&mut *self.store, seen, spot, account_id)
    }

    pub fn edit_draft(
        &mut self,
        seen: &Draft,
        year: u16,
        input: &EntryInput,
        others: &[&Draft],
        today: Date,
    ) -> Result<()> {
        let years = self.open_years(today)?;
        draft::edit_draft(&mut *self.store, seen, year, input, others, Some(years))
    }

    pub fn fill_amount(&mut self, seen: &Draft, spot: Option<Spot>, amount: &str) -> Result<()> {
        draft::fill_amount(&mut *self.store, seen, spot, amount)
    }

    pub fn fill_summary(&mut self, seen: &Draft, summary: &str) -> Result<()> {
        draft::fill_summary(&mut *self.store, seen, summary)
    }

    pub fn fill_date(&mut self, seen: &Draft, year: u16, date: &str, today: Date) -> Result<()> {
        let years = self.open_years(today)?;
        draft::fill_date(&mut *self.store, seen, year, date, years)
    }

    pub fn keep_copies(&mut self, seen: &Draft) -> Result<()> {
        draft::keep_copies(&mut *self.store, seen)
    }

    pub fn keep_one(&mut self, seen: &Draft) -> Result<()> {
        draft::keep_one(&mut *self.store, seen)
    }

    pub fn rename_drafts(&mut self, set: i64, title: &str) -> Result<()> {
        draft::rename_drafts(&mut *self.store, set, title)
    }

    pub fn reject(&mut self, ids: &[i64]) -> Result<()> {
        draft::reject(&mut *self.store, ids)
    }

    pub fn undo_reject(&mut self, ids: &[i64]) -> Result<()> {
        draft::undo_reject(&mut *self.store, ids)
    }

    pub fn settle(&mut self, seen: &[&Draft]) -> Result<()> {
        draft::settle(&mut *self.store, seen)
    }

    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        draft::pending(&*self.store)
    }

    pub fn pending_in(&self, year: u16) -> Result<Vec<DraftSet>> {
        draft::pending_in(&*self.store, year)
    }

    // 明細と領収書の取り込み

    pub fn sources(&self, year: u16) -> Result<Vec<SourceView>> {
        source::sources(&*self.store, year)
    }

    pub fn start_reading(&mut self, file: SourceFile, year: u16, today: Date) -> Result<Option<ReadJob>> {
        source::start_reading(&mut *self.store, file, year, today)
    }

    pub fn save_read(&mut self, read: &Source) -> Result<i64> {
        source::save_read(&mut *self.store, read)
    }

    pub fn choose_wallet(&mut self, id: i64, account_id: AccountId) -> Result<()> {
        source::choose_wallet(&mut *self.store, id, account_id)
    }

    pub fn remove_source(&mut self, id: i64) -> Result<()> {
        source::remove_source(&mut *self.store, id)
    }

    pub fn start_sorting(&self, ids: &[i64], today: Date) -> Result<SortJob> {
        source::start_sorting(&*self.store, ids, today)
    }

    pub fn save_sorted(&mut self, sorted: &Sorted) -> Result<i64> {
        source::save_sorted(&mut *self.store, sorted)
    }

    // 仕訳

    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        entry::entries(&*self.store, year)
    }

    pub fn find_entries(&self, year: u16, filter: &Filter) -> Result<Found> {
        entry::find_entries(&*self.store, year, filter)
    }

    pub fn history(&self, no: EntryNo) -> Result<Vec<EntryView>> {
        entry::history(&*self.store, no)
    }

    pub fn register(&mut self, year: u16, input: &EntryInput) -> Result<EntryNo> {
        entry::register(&mut *self.store, year, input)
    }

    pub fn remove(&mut self, no: EntryNo, base_rev: Rev, reason: &str) -> Result<usize> {
        entry::remove(&mut *self.store, no, base_rev, reason)
    }

    pub fn restore(&mut self, no: EntryNo) -> Result<()> {
        entry::restore(&mut *self.store, no)
    }

    pub fn revise(&mut self, no: EntryNo, base_rev: Rev, year: u16, input: &EntryInput, reason: &str) -> Result<usize> {
        entry::revise(&mut *self.store, no, base_rev, year, input, reason)
    }

    // 開始残高

    pub fn opening_capital(&self, input: &Opening) -> Result<Option<i64>> {
        opening::opening_capital(&*self.store, input)
    }

    pub fn saved_opening(&self) -> Result<Opening> {
        opening::saved_opening(&*self.store)
    }

    pub fn set_opening(&mut self, input: &Opening) -> Result<()> {
        opening::set_opening(&mut *self.store, input)
    }

    pub fn start_choices(&self, today: Date) -> Result<Vec<u16>> {
        opening::start_choices(&*self.store, today.year())
    }

    pub fn open_years(&self, today: Date) -> Result<RangeInclusive<u16>> {
        opening::open_years(&*self.store, today.year())
    }

    pub fn start_year(&self) -> Result<Option<u16>> {
        opening::start_year(&*self.store)
    }

    // 家事按分

    pub fn ratios(&self, year: u16) -> Result<Vec<Ratio>> {
        ratio::ratios(&*self.store, year)
    }

    pub fn set_ratio(&mut self, year: u16, account_id: AccountId, percent: &str) -> Result<()> {
        ratio::set_ratio(&mut *self.store, year, account_id, percent)
    }

    // 抜け漏れ

    pub fn recurrings(&self, year: u16, today: Date) -> Result<Recurrings> {
        recurring::recurrings(&*self.store, year, today)
    }

    pub fn skip_month(&mut self, item: &Recurring, month: Month, skip: bool) -> Result<()> {
        recurring::skip_month(&mut *self.store, item, month, skip)
    }

    pub fn hide_item(&mut self, key: &RecurringKey, hide: bool) -> Result<()> {
        recurring::hide_item(&mut *self.store, key, hide)
    }

    // 表記ゆれと二重登録

    pub fn mistakes(&self, year: u16) -> Result<Mistakes> {
        mistake::mistakes(&*self.store, year)
    }

    pub fn align_typo(&mut self, typo: &Typo) -> Result<usize> {
        mistake::align_typo(&mut *self.store, typo)
    }

    pub fn undo_align(&mut self, typo: &Typo) -> Result<usize> {
        mistake::undo_align(&mut *self.store, typo)
    }

    pub fn keep_typo(&mut self, typo: &Typo, keep: bool) -> Result<()> {
        mistake::keep_typo(&mut *self.store, typo, keep)
    }

    pub fn keep_double(&mut self, double: &Double, keep: bool) -> Result<()> {
        mistake::keep_double(&mut *self.store, double, keep)
    }

    // 帳簿と決算書

    pub fn books(&self, year: u16) -> Result<Books> {
        report::books(&*self.store, year)
    }

    pub fn postings(&self, year: u16, account_id: AccountId) -> Result<Vec<Posting>> {
        report::postings(&*self.store, year, account_id)
    }

    pub fn printout(&self, year: u16, made: Date) -> Result<Printout> {
        report::printout(&*self.store, year, made)
    }

    // 年末の在庫

    pub fn set_stock(&mut self, year: u16, amount: &str) -> Result<()> {
        stock::set_stock(&mut *self.store, year, amount)
    }

    pub fn stock_missing(&self, year: u16) -> Result<bool> {
        stock::stock_missing(&*self.store, year)
    }

    // ほかのソフトによる変更

    pub fn outside_changes(&self) -> Result<i64> {
        sync::outside_changes(&*self.store)
    }

    // 使うAI

    pub fn saved_ai(&self) -> Result<ChosenAi> {
        ai::saved_ai(&*self.store)
    }

    pub fn set_ai(&mut self, ai: ChosenAi) -> Result<()> {
        ai::set_ai(&mut *self.store, ai)
    }

    // 画面の配色

    pub fn saved_theme(&self) -> Result<Option<Theme>> {
        theme::saved_theme(&*self.store)
    }

    pub fn set_theme(&mut self, theme: Theme) -> Result<()> {
        theme::set_theme(&mut *self.store, theme)
    }

    pub fn saved_accent(&self) -> Result<Accent> {
        theme::saved_accent(&*self.store)
    }

    pub fn set_accent(&mut self, accent: Accent) -> Result<()> {
        theme::set_accent(&mut *self.store, accent)
    }
}
