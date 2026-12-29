use crate::{RecurringKey, Result, WatchRepository};

/// 決まって来るものを、行ごと抜け漏れに出さない。`hide` が `false` なら、また出す
pub fn hide_item(watches: &mut dyn WatchRepository, key: &RecurringKey, hide: bool) -> Result<()> {
    let mut watch = watches.watch(key)?;
    watch.hidden = hide;
    watches.set_watch(key, &watch)
}
