use crate::{Month, Recurring, Result, WatchRepository};

/// 来なくてよいことにした月を、抜けに戻す
pub fn resume_watching(watches: &mut dyn WatchRepository, item: &Recurring, month: Month) -> Result<()> {
    let mut watch = watches.watch(&item.key)?;
    watch.resume(month);
    watches.set_watch(&item.key, &watch)
}
