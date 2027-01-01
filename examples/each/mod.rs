//! Does the same work for many things on a few threads, and keeps their order.
//! Provenance: original code.

use std::sync::atomic::{AtomicUsize, Ordering};

const THREADS: usize = 6;

pub fn each<T: Sync, R: Send>(
    items: &[T],
    work: impl Fn(&T) -> R + Sync,
) -> Result<Vec<R>, String> {
    let next = AtomicUsize::new(0);
    let some = || {
        let mut out = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(i) else {
                return out;
            };
            out.push((i, work(item)));
        }
    };
    let count = std::thread::available_parallelism().map_or(1, |n| n.get().min(THREADS));
    let mut all: Vec<(usize, R)> = Vec::new();
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..count).map(|_| scope.spawn(some)).collect();
        for thread in threads {
            all.extend(thread.join().map_err(|_| "a part of the work stopped")?);
        }
        Ok::<(), String>(())
    })?;
    all.sort_by_key(|(i, _)| *i);
    Ok(all.into_iter().map(|(_, r)| r).collect())
}
