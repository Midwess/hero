#![cfg(all(
    feature = "allocator-heap-profiling",
    not(target_family = "wasm"),
    not(target_env = "msvc")
))]
#![forbid(unsafe_code)]

// With the named feature on, dhat replaces jemalloc as the global allocator.
#[hero::main(memory = "throughput", heap_profiling = "allocator-heap-profiling")]
fn installed() {}

#[test]
fn dhat_serves_allocations() {
    installed();
    let _profiler = hero::allocator::dhat::Profiler::builder().testing().build();
    let block = vec![1u8; 1 << 20];
    let stats = hero::allocator::dhat::HeapStats::get();
    assert!(stats.curr_bytes >= block.len());
}
