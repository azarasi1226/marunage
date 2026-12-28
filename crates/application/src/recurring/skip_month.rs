use crate::{Month, Recurring, Result, WatchRepository};

/// その月は来なかったことにする
pub fn skip_month(watches: &mut dyn WatchRepository, item: &Recurring, month: Month) -> Result<()> {
    let mut watch = watches.watch(&item.key)?;
    watch.skip(month);
    watches.set_watch(&item.key, &watch)
}
