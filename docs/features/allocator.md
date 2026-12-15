---
feature: allocator
api_root: hero::allocator
targets: [native]
implies: []
catalog_schema: 1
---

# allocator

Install jemalloc with a memory profile and turn transparent huge pages off.

## Enable

```toml
[dependencies]
hero = {
    package = "midwess-hero",
    version = "1",
    features = ["allocator"]
}
```

## Availability

- API root: `hero::allocator`
- Target: Native
- Implied Hero features: None

## Enable When

- A binary chooses its global allocator and memory profile with #[hero::main].
- A service reports allocator memory in health logs through hero::allocator::stats.

## Primary APIs

- `hero::main`
- `hero::allocator::stats`
- `hero::allocator::Stats`
- `hero::allocator::disable_transparent_huge_pages`

## Import Example

```rust,no_run
use hero::main;
```

## Environment

- `_RJEM_MALLOC_CONF`

## Selection Notes

- Hero's default feature set is empty.
- Enable `allocator` only when the consuming code uses this capability.
- Features listed under "Implied Hero features" are enabled automatically by Cargo.
- Validate the consuming project's actual target after changing its feature list.

## Related Documentation

- [Feature index](README.md)
- [Hero overview](../../README.md)
- [Machine-readable catalog](../../hero.features.json)
