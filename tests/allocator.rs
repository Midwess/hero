#![cfg(all(
    feature = "allocator",
    not(feature = "allocator-heap-profiling"),
    not(target_family = "wasm"),
    not(target_env = "msvc")
))]
// The attribute's output must build in crates that forbid unsafe code.
#![forbid(unsafe_code)]

#[hero::main(memory = "lean")]
fn installed() {}

#[test]
fn the_lean_profile_configures_jemalloc() {
    installed();
    assert_eq!(tikv_jemalloc_ctl::opt::narenas::read().unwrap(), 1);
    assert_eq!(tikv_jemalloc_ctl::opt::tcache_max::read().unwrap(), 1024);
    assert_eq!(
        tikv_jemalloc_ctl::opt::background_thread::read().unwrap(),
        cfg!(target_os = "linux")
    );
}

#[test]
fn stats_count_what_the_program_holds() {
    let block = vec![1u8; 4 << 20];
    let stats = hero::allocator::stats().unwrap();
    assert!(stats.allocated >= block.len());
    assert!(stats.active >= stats.allocated);
    assert!(stats.resident >= stats.active);
    drop(block);
}

#[cfg(target_os = "linux")]
#[test]
fn huge_pages_are_off_before_main() {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    assert!(status.lines().any(|line| line.split_whitespace().eq(["THP_enabled:", "0"])));
}
