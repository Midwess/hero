---
feature: allocator-heap-profiling
api_root: hero::allocator
targets: [native]
implies: [allocator]
catalog_schema: 1
---

# allocator-heap-profiling

Swap jemalloc for the dhat heap profiler behind a binary feature.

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

- A binary records heap profiles with dhat through #[hero::main(heap_profiling = "...")].

## Primary APIs

- `hero::allocator::dhat`

## Import Example

```rust,no_run
use hero::allocator::dhat;
```

## Environment

This feature does not define environment variables.

## Selection Notes

- Hero's default feature set is empty.
- Enable `allocator-heap-profiling` only when the consuming code uses this capability.
- Features listed under "Implied Hero features" are enabled automatically by Cargo.
- Validate the consuming project's actual target after changing its feature list.

## Related Documentation

- [Feature index](README.md)
- [Hero overview](../../README.md)
- [Machine-readable catalog](../../hero.features.json)
