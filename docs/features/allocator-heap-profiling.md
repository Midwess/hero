---
feature: allocator-heap-profiling
api_root: hero::allocator
targets: [native]
implies: [allocator]
catalog_schema: 1
---

# allocator-heap-profiling

Replace jemalloc with the dhat heap profiler and profile every #[hero::main] binary of the build.

## Enable

```toml
[dependencies]
hero = {
    package = "midwess-hero",
    version = "1",
    features = ["allocator-heap-profiling"]
}
```

## Availability

- API root: `hero::allocator`
- Target: Native
- Implied Hero features: `allocator`

## Enable When

- A build records heap profiles, for instance cargo build --features hero/allocator-heap-profiling.

## Primary APIs

- `hero::allocator::finish_heap_profile`
- `hero::allocator::HeapProfile`

## Import Example

```rust,no_run
use hero::allocator::finish_heap_profile;
```

## Environment

- `HERO_HEAP_PROFILE`

## Selection Notes

- Hero's default feature set is empty.
- Enable `allocator-heap-profiling` only when the consuming code uses this capability.
- Features listed under "Implied Hero features" are enabled automatically by Cargo.
- Validate the consuming project's actual target after changing its feature list.

## Related Documentation

- [Feature index](README.md)
- [Hero overview](../../README.md)
- [Machine-readable catalog](../../hero.features.json)
