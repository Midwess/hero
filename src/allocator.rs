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

/// The dhat heap profiler, which [`crate::main`] installs instead of jemalloc when the
/// `allocator-heap-profiling` feature is on.
#[cfg(feature = "allocator-heap-profiling")]
pub use dhat;

/// The heap profile in progress, from [`HeapProfile::start`] until it is written.
#[cfg(feature = "allocator-heap-profiling")]
static HEAP_PROFILE: std::sync::Mutex<Option<dhat::Profiler>> = std::sync::Mutex::new(None);

/// Records a dhat heap profile while it lives. [`crate::main`] starts one as `main` begins
/// when the `allocator-heap-profiling` feature is on; the profile is written when it
/// drops, at the end of `main`.
#[cfg(feature = "allocator-heap-profiling")]
pub struct HeapProfile(());

#[cfg(feature = "allocator-heap-profiling")]
impl HeapProfile {
    /// Starts profiling every allocation. The profile goes to the file named by
    /// `HERO_HEAP_PROFILE`, `dhat-heap.json` in the working directory by default, with
    /// call stacks up to 40 frames deep.
    pub fn start() -> Self {
        let file = std::env::var_os("HERO_HEAP_PROFILE")
            .filter(|file| !file.is_empty())
            .unwrap_or_else(|| "dhat-heap.json".into());
        let profiler = dhat::Profiler::builder().file_name(file).trim_backtraces(Some(40)).build();
        *HEAP_PROFILE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(profiler);
        Self(())
    }
}

#[cfg(feature = "allocator-heap-profiling")]
impl Drop for HeapProfile {
    fn drop(&mut self) {
        finish_heap_profile();
    }
}

/// Writes the heap profile now, for a process that does not return from `main`. Later
/// calls, and every call in a build without `allocator-heap-profiling`, do nothing.
pub fn finish_heap_profile() {
    #[cfg(feature = "allocator-heap-profiling")]
    drop(HEAP_PROFILE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take());
}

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
/// While a heap profile runs (`allocator-heap-profiling`), `allocated` and `active` are
/// dhat's live heap and `resident` is 0, since dhat does not track pages; before it starts
/// or after it is written, `None`.
pub fn stats() -> Option<Stats> {
    #[cfg(feature = "allocator-heap-profiling")]
    {
        let profile = HEAP_PROFILE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        profile.as_ref()?;
        let live = dhat::HeapStats::get().curr_bytes;
        Some(Stats {
            allocated: live,
            active: live,
            resident: 0,
        })
    }
    #[cfg(all(not(feature = "allocator-heap-profiling"), not(target_env = "msvc")))]
    {
        use tikv_jemalloc_ctl::{epoch, stats};
        epoch::advance().ok()?;
        Some(Stats {
            allocated: stats::allocated::read().ok()?,
            active: stats::active::read().ok()?,
            resident: stats::resident::read().ok()?,
        })
    }
    #[cfg(all(not(feature = "allocator-heap-profiling"), target_env = "msvc"))]
    None
}
