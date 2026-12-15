//! Attribute macros re-exported by `midwess-hero`. Use them through `hero::main`; see that
//! item for the documentation.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::{parse::Parser, ItemFn, LitBool, LitInt, LitStr};

/// Installs the process allocator and its memory policy, from one line above `main`.
///
/// ```ignore
/// #[hero::main(memory = "lean")]
/// #[tokio::main]
/// async fn main() {
///     // unchanged
/// }
/// ```
///
/// The function is left as written, so the attribute stacks with `#[tokio::main]` in
/// either order and also works on a plain `fn main`. Next to it the attribute adds the
/// `#[global_allocator]` (jemalloc), the jemalloc options of the chosen profile, and, on
/// Linux, a load-time constructor that turns transparent huge pages off for the process
/// before its first allocation. Use it once per binary.
///
/// # Profiles
///
/// From least memory to least CPU:
///
/// - `frugal`: frees memory to the system at once and keeps no per-thread caches
///   (`narenas:1,tcache:false,dirty_decay_ms:0,muzzy_decay_ms:0`). Lowest memory, but
///   every allocation takes the arena's lock and every freed page costs a system call
///   and later a page fault: allocation-heavy work can run several times slower. Use it
///   only for processes that rarely allocate, such as sidecars and idle daemons. Not yet
///   measured.
/// - `lean` (the default): one arena shared by every thread, small per-thread caches,
///   freed pages returned after one second by a background thread
///   (`narenas:1,tcache_max:1024,dirty_decay_ms:1000,muzzy_decay_ms:0,background_thread:true`).
///   A block freed on another thread goes back to the shared arena, so idle threads do
///   not keep memory. On Railway one Elastic file-system core measured 21 MiB while
///   reading and 17 MiB after use, 30–40% below mimalloc v3, with the same CPU time and
///   throughput. Use it for most services.
/// - `throughput`: four arenas, so up to four threads allocate without waiting on each
///   other; freed pages returned after 500 ms
///   (`narenas:4,tcache_max:1024,dirty_decay_ms:500,muzzy_decay_ms:0,background_thread:true`).
///   Uses more memory after bursts, because each arena keeps its own freed pages until
///   they are returned. Use it where many threads allocate at once, such as a metadata
///   broker. Not yet measured against `lean`.
///
/// Every profile turns transparent huge pages off: hosts that back memory with 2 MiB
/// pages keep a partly freed page wholly resident, which tripled the memory of a small
/// service on Railway. jemalloc's background thread is left out on macOS, where it made
/// every allocation take a global lock.
///
/// # Options
///
/// - `memory = "lean" | "throughput" | "frugal"`: the profile.
/// - `decay_ms = N`: how long freed pages wait before going back to the system; shorter
///   trades CPU for memory.
/// - `arenas = N`: how many threads can allocate at once without waiting on each other;
///   each arena keeps its own freed pages.
/// - `huge_pages = true`: leaves transparent huge pages as the host sets them.
/// - `heap_profiling = "feature"`: when the binary's Cargo feature of that name is on,
///   installs dhat (`hero::allocator::dhat::Alloc`) instead of jemalloc, for heap
///   profiles. The program starts its own `dhat::Profiler`. The feature must enable
///   Hero's `allocator-heap-profiling`.
/// - `crate = "path"`: the path Hero is imported under, when the attribute cannot find it
///   in the binary's manifest.
///
/// `MALLOC_CONF` (with Hero's `allocator-c-malloc`, on Linux) or `_RJEM_MALLOC_CONF`
/// overrides the profile's jemalloc options at run time. jemalloc is not used on
/// WebAssembly or Windows MSVC targets, where the system allocator stays.
#[proc_macro_attribute]
pub fn main(attributes: TokenStream, item: TokenStream) -> TokenStream {
    match expand(attributes.into(), item.into()) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

/// The settings named in the attribute.
struct Settings {
    profile: String,
    decay_ms: Option<u64>,
    arenas: Option<u32>,
    huge_pages: bool,
    heap_profiling: Option<String>,
    path: Option<syn::Path>,
}

fn expand(attributes: Tokens, item: Tokens) -> syn::Result<Tokens> {
    let function: ItemFn = syn::parse2(item)?;
    let mut settings = Settings {
        profile: "lean".to_owned(),
        decay_ms: None,
        arenas: None,
        huge_pages: false,
        heap_profiling: None,
        path: None,
    };
    syn::meta::parser(|meta| {
        let value = meta.value()?;
        if meta.path.is_ident("memory") {
            let profile = value.parse::<LitStr>()?;
            if !matches!(profile.value().as_str(), "lean" | "throughput" | "frugal") {
                return Err(syn::Error::new(
                    profile.span(),
                    "memory is one of \"lean\", \"throughput\" or \"frugal\"",
                ));
            }
            settings.profile = profile.value();
        } else if meta.path.is_ident("decay_ms") {
            settings.decay_ms = Some(value.parse::<LitInt>()?.base10_parse()?);
        } else if meta.path.is_ident("arenas") {
            let arenas = value.parse::<LitInt>()?;
            settings.arenas = Some(arenas.base10_parse()?);
            if settings.arenas == Some(0) {
                return Err(syn::Error::new(arenas.span(), "arenas is at least 1"));
            }
        } else if meta.path.is_ident("huge_pages") {
            settings.huge_pages = value.parse::<LitBool>()?.value;
        } else if meta.path.is_ident("heap_profiling") {
            settings.heap_profiling = Some(value.parse::<LitStr>()?.value());
        } else if meta.path.is_ident("crate") {
            settings.path = Some(value.parse::<LitStr>()?.parse()?);
        } else {
            return Err(meta.error("expected memory, decay_ms, arenas, huge_pages, heap_profiling or crate"));
        }
        Ok(())
    })
    .parse2(attributes)?;

    let hero = match settings.path.take() {
        Some(path) => quote!(#path),
        None => hero_path()?,
    };
    // jemalloc is the allocator unless the binary's profiling feature swaps in dhat.
    let jemalloc = match &settings.heap_profiling {
        Some(feature) => quote!(all(not(target_family = "wasm"), not(target_env = "msvc"), not(feature = #feature))),
        None => quote!(all(not(target_family = "wasm"), not(target_env = "msvc"))),
    };
    let dhat = settings.heap_profiling.as_ref().map(|feature| {
        quote! {
            #[cfg(all(not(target_family = "wasm"), feature = #feature))]
            #[global_allocator]
            static __HERO_ALLOCATOR: #hero::allocator::dhat::Alloc = #hero::allocator::dhat::Alloc;
        }
    });
    let linux = options(&settings, true);
    let other = options(&settings, false);
    let (linux_length, other_length) = (linux.len(), other.len());
    let (linux, other) = (
        syn::LitByteStr::new(&linux, Span::call_site()),
        syn::LitByteStr::new(&other, Span::call_site()),
    );
    // With the C library's malloc served too, jemalloc reads unprefixed names on Linux.
    let linux_symbol = if cfg!(feature = "c-malloc") {
        "malloc_conf"
    } else {
        "_rjem_malloc_conf"
    };
    let huge_pages = (!settings.huge_pages).then(|| {
        quote! {
            #[cfg(target_os = "linux")]
            #[used]
            #[unsafe(link_section = ".init_array")]
            static __HERO_HUGE_PAGES_OFF: extern "C" fn() = {
                extern "C" fn huge_pages_off() {
                    #hero::allocator::disable_transparent_huge_pages();
                }
                huge_pages_off
            };
        }
    });

    Ok(quote! {
        #[cfg(#jemalloc)]
        #[global_allocator]
        static __HERO_ALLOCATOR: #hero::allocator::Jemalloc = #hero::allocator::Jemalloc;

        #[cfg(all(#jemalloc, target_os = "linux"))]
        #[used]
        #[unsafe(export_name = #linux_symbol)]
        static __HERO_MALLOC_CONF: &[u8; #linux_length] = #linux;

        #[cfg(all(#jemalloc, not(target_os = "linux")))]
        #[used]
        #[unsafe(export_name = "_rjem_malloc_conf")]
        static __HERO_MALLOC_CONF: &[u8; #other_length] = #other;

        #dhat
        #huge_pages
        #function
    })
}

/// The profile's jemalloc options as a NUL-terminated string. The background thread is
/// requested only on Linux.
fn options(settings: &Settings, linux: bool) -> Vec<u8> {
    let (arenas, decay, rest) = match settings.profile.as_str() {
        "frugal" => (1, 0, "tcache:false,muzzy_decay_ms:0"),
        "throughput" => (4, 500, "tcache_max:1024,muzzy_decay_ms:0"),
        _ => (1, 1000, "tcache_max:1024,muzzy_decay_ms:0"),
    };
    let arenas = settings.arenas.unwrap_or(arenas);
    let decay = settings.decay_ms.unwrap_or(decay);
    let mut options = format!("narenas:{arenas},dirty_decay_ms:{decay},{rest}");
    // A zero decay frees at once and needs no thread to do it later.
    if linux && decay > 0 {
        options.push_str(",background_thread:true");
    }
    options.push('\0');
    options.into_bytes()
}

/// How the binary imports Hero: its own name for the dependency, or `hero` inside Hero.
fn hero_path() -> syn::Result<Tokens> {
    use proc_macro_crate::{crate_name, FoundCrate};
    match crate_name("midwess-hero") {
        Ok(FoundCrate::Itself) => Ok(quote!(::hero)),
        // A dependency that is not renamed is imported under its library name.
        Ok(FoundCrate::Name(name)) if name == "midwess_hero" => Ok(quote!(::hero)),
        Ok(FoundCrate::Name(name)) => {
            let name = syn::Ident::new(&name, Span::call_site());
            Ok(quote!(::#name))
        }
        Err(error) => Err(syn::Error::new(
            Span::call_site(),
            format!("hero::main could not find midwess-hero in Cargo.toml ({error}); name it with crate = \"...\""),
        )),
    }
}
