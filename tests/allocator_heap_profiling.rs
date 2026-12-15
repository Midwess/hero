#![cfg(all(
    feature = "allocator-heap-profiling",
    not(target_family = "wasm"),
    not(target_env = "msvc")
))]
#![forbid(unsafe_code)]

// With allocator-heap-profiling on, dhat replaces jemalloc and profiles the function.
#[hero::main(memory = "throughput")]
fn profiled(file: &std::path::Path) {
    let block = vec![1u8; 1 << 20];
    let stats = hero::allocator::stats().unwrap();
    assert!(stats.allocated >= block.len());
    hero::allocator::finish_heap_profile();
    assert!(file.exists());
    assert_eq!(hero::allocator::stats(), None);
}

#[test]
fn the_profile_covers_main_and_is_written() {
    let file = std::env::temp_dir().join(format!("hero-heap-{}.json", std::process::id()));
    std::env::set_var("HERO_HEAP_PROFILE", &file);
    profiled(&file);
    let _ = std::fs::remove_file(file);
}
