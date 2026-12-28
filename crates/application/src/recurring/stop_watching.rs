use crate::{Month, Recurring, Result, WatchRepository};

/// 解約したものや、決まって来るわけではないものを、`from` から後は見張らない
pub fn stop_watching(watches: &mut dyn WatchRepository, item: &Recurring, from: Month) -> Result<()> {
    let mut watch = watches.watch(&item.key)?;
    watch.stop(from);
    watches.set_watch(&item.key, &watch)
}
