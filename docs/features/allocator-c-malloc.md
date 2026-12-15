---
feature: allocator-c-malloc
api_root: hero::allocator
targets: [native]
implies: [allocator]
catalog_schema: 1
---

# allocator-c-malloc

Serve the C library's malloc from jemalloc on Linux as well.

## Enable

```toml
[dependencies]
hero = {
    package = "midwess-hero",
    version = "1",
    features = ["allocator-c-malloc"]
}
```

## Availability

- API root: `hero::allocator`
- Target: Native
- Implied Hero features: `allocator`

## Enable When

- A binary links C libraries, such as zstd or TLS, whose memory should follow the same profile.

## Primary APIs

- `hero::main`

## Import Example

```rust,no_run
use hero::main;
```

## Environment

- `MALLOC_CONF`

## Selection Notes

- Hero's default feature set is empty.
- Enable `allocator-c-malloc` only when the consuming code uses this capability.
- Features listed under "Implied Hero features" are enabled automatically by Cargo.
- Validate the consuming project's actual target after changing its feature list.

## Related Documentation

- [Feature index](README.md)
- [Hero overview](../../README.md)
- [Machine-readable catalog](../../hero.features.json)
