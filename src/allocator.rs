//! The process allocator and its memory policy, chosen with [`crate::main`].
//!
//! `#[hero::main(memory = "lean")]` above `main` installs jemalloc with the profile's
//! options and turns transparent huge pages off for the process. Services billed by
//! resident memory keep less of it this way: jemalloc returns a block freed on any thread
//! to an arena every thread reuses, and a background thread hands freed pages back to the
//! system after the profile's delay, even while the process is idle. The profiles and
//! their CPU and memory trade-offs are listed on [`crate::main`].
//!
//! [`stats`] reports what jemalloc holds, for health logs that explain a process's memory.

/// jemalloc as a Rust global allocator. [`crate::main`] installs it; name it directly only
/// to install it by hand.
#[cfg(not(target_env = "msvc"))]
pub use tikv_jemallocator::Jemalloc;

/// The dhat heap profiler, which [`crate::main`] installs instead of jemalloc when its
/// `heap_profiling` feature is on. Start a `dhat::Profiler` in `main` to record a profile.
#[cfg(feature = "allocator-heap-profiling")]
pub use dhat;

/// Turns transparent huge pages off for the whole process, for memory mapped from now on.
///
/// Hosts that back anonymous memory with 2 MiB pages keep such a page wholly resident
/// while any byte of it is in use, so a process that frees memory in small pieces keeps
/// far more resident than it uses. [`crate::main`] calls this from a load-time
/// constructor, before the first allocation. Elsewhere than Linux it does nothing, and a
/// kernel that refuses the request leaves huge pages as they were.
pub fn disable_transparent_huge_pages() {
    #[cfg(target_os = "linux")]
    let _ = rustix::thread::disable_transparent_huge_pages(true);
}

/// What jemalloc holds, in bytes, as read by [`stats`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Bytes the program has allocated and not freed.
    pub allocated: usize,
    /// Bytes in the pages that hold those allocations, including their unused space.
    pub active: usize,
    /// Bytes jemalloc keeps resident: active pages, its own metadata, and freed pages not
    /// yet returned to the system.
    pub resident: usize,
}

/// Reads jemalloc's counters, refreshed at the moment of the call.
///
/// `resident` minus `allocated` is what the allocator keeps beyond the program's live
/// data. Returns `None` when jemalloc does not answer, such as on targets without it.
/// When dhat is the global allocator the counters cover only what jemalloc served, which
/// is close to nothing.
pub fn stats() -> Option<Stats> {
    #[cfg(not(target_env = "msvc"))]
    {
        use tikv_jemalloc_ctl::{epoch, stats};
        epoch::advance().ok()?;
        Some(Stats {
            allocated: stats::allocated::read().ok()?,
            active: stats::active::read().ok()?,
            resident: stats::resident::read().ok()?,
        })
    }
    #[cfg(target_env = "msvc")]
    None
}
