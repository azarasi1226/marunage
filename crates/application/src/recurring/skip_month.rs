use crate::{Month, Recurring, Result, WatchRepository};

/// その月は来なかったことにする。`skip` が `false` なら、抜けに戻す
pub fn skip_month(watches: &mut dyn WatchRepository, item: &Recurring, month: Month, skip: bool) -> Result<()> {
    let mut watch = watches.watch(&item.key)?;
    watch.skip(month, skip);
    watches.set_watch(&item.key, &watch)
}
