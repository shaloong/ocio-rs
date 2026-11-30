# ocio-rs

[![CI](https://github.com/shaloong/ocio-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/shaloong/ocio-rs/actions)
[![crates.io](https://img.shields.io/crates/v/ocio-rs)](https://crates.io/crates/ocio-rs)
[![docs.rs](https://img.shields.io/docsrs/ocio-rs)](https://docs.rs/ocio-rs)
[![license](https://img.shields.io/crates/l/ocio-rs)](LICENSE)

Rust bindings for [OpenColorIO](https://opencolorio.org/).

Version 0.5 uses a compatible installed OpenColorIO (`>= 2.4.1, < 2.7`)
when available and otherwise builds the vendored OpenColorIO 2.6.0.
The baseline Rust interface works across that range. Enable `v2_6` if
your application uses interfaces added in OpenColorIO 2.6.

> [中文文档](docs/README_zh-CN.md)

> Breaking API updates are tracked in [docs/MIGRATION.md](docs/MIGRATION.md).

Recent bundled validation now covers more than linkability and smoke tests for
several high-use runtime paths, including:

- `Config` multi-config/display-view behavior and virtual/shared-view metadata
- `FileRules` insertion, regex/custom-key round trips, and config attachment
- `ViewingRules` safe wrapper behavior, editable-copy independence, and config attachment
- `DynamicProperty` runtime behavior across `Processor`, `CPUProcessor`, and
  extracted GPU descriptors
- `GpuShaderDesc` extraction structure, resource metadata, creator settings,
  descriptor-side dynamic-property access, manual shader-text assembly, and
  manual texture and uniform insertion
- `CPUProcessor` packed/pixel execution paths, including stride-preserving
  behavior for `RGB(A)` buffers

For most applications:

```toml
[dependencies]
ocio-rs = "0.5"
```

For an application or plugin that must use an installed OpenColorIO:

```toml
[dependencies]
ocio-rs = { version = "0.5", features = ["system"] }
```

This configuration uses an installed OpenColorIO. Distribution packages and
plugins such as GStreamer should normally use this backend. For shared-library
linking, set `OCIO_RS_LINK=dynamic` in the build environment and install the
OpenColorIO development package plus `pkg-config`. For a source build instead,
use `features = ["bundled"]`. Add the interface feature your code needs:
`v2_5` for 2.5.1+ or `v2_6` for 2.6.x.
See the [0.5 migration notes](docs/MIGRATION.md#050) for breaking changes.

## Build

`cargo build` probes for compatible system OpenColorIO and otherwise
builds bundled 2.6.0. The source build needs a C++17 toolchain and CMake 3.17
or newer. Real-backend failures stop the build. For API-shape
testing only, select `--no-default-features --features stub`; this backend
does not perform color processing and ignores OCIO-dependent tests.

```bash
cargo build
cargo test
```

**Real OCIO mode**:

```bash
# Build the vendored OCIO source and link statically
git clone --recursive https://github.com/shaloong/ocio-rs
cd ocio-rs
cargo build --features bundled

# Build bundled OCIO as shared libraries
OCIO_RS_LINK=dynamic cargo build --features bundled

# Use a pre-installed OCIO discoverable through pkg-config
cargo build --features system

# Legacy equivalent retained for compatibility
OCIO_RS_ENABLE_REAL=1 cargo build

# Use a pre-installed OCIO from a custom prefix
OCIO_INSTALL_DIR=/path/to/ocio cargo build --features system

# Use a pre-installed shared OCIO library instead of static libs
OCIO_INSTALL_DIR=/path/to/ocio OCIO_RS_LINK=dynamic cargo build --features system

# Explicit test-only stub
cargo build --no-default-features --features stub
```

`OCIO_SOURCE_DIR` is consumed only when a source build is selected. To force
its use instead of a compatible system library, enable `bundled` without
`OCIO_INSTALL_DIR`. An invalid explicit source directory is an error, not a
request to use vendored sources. An explicit installation prefix cannot be
combined with forcing an internal source build.

Installed mode accepts OpenColorIO `>= 2.4.1, < 2.7`, raised to
`>= 2.5.1, < 2.7` by `v2_5` and `>= 2.6.0, < 2.7` by `v2_6`. It first probes
`opencolorio` / `OpenColorIO` through pkg-config. `OCIO_INSTALL_DIR` prepends
the prefix's `lib/pkgconfig`, `lib64/pkgconfig`, and `share/pkgconfig`
directories; for older installations without a `.pc` file, the conventional
`include`, `lib`, and `lib64` layout remains supported. `PKG_CONFIG_PATH` can
also be set directly.

Backend features are additive, as Cargo requires for dependency unification:
the default `auto` probes the system then builds bundled sources, `system`
requires an installed library, and `bundled` takes precedence when combined
with `system`. `stub` conflicts with real backend features; select it with
`default-features = false`. With defaults disabled and no backend selected,
the system library is required. `OCIO_RS_ENABLE_REAL=0/1` remains a legacy
adapter; invalid values and conflicting choices fail the build.

The `bundled` feature builds the vendored source by default, preserving its
historical behavior. Set
`SYSTEM_DEPS_OPENCOLORIO_BUILD_INTERNAL=auto` to prefer a compatible installed
OpenColorIO and fall back to the bundled source only when probing fails.
Installed-library discovery requires a `pkg-config` executable. The bundled
source build describes its own install prefix directly and does not require
pkg-config, including on Windows.

`OCIO_RS_LINK` defaults to `static` for compatibility. Set it to `dynamic`
(`shared` and `dylib` are also accepted) when `OCIO_INSTALL_DIR` points at an
OpenColorIO install with shared libraries. Make sure your platform loader can
find the OCIO runtime library at execution time, for example via
`LD_LIBRARY_PATH`, `DYLD_LIBRARY_PATH`, `PATH`, or your package manager's normal
runtime setup. On Windows, add the installation's `bin` directory and any
required dependency DLL directories to `PATH`; the build does not copy DLLs
into Cargo's shared output directory.

The `ocio-sys` package vendors the upstream OpenColorIO source tree
plus the transitive dependency sources used by the current bundled build
configuration. The packaged `ocio-sys` crate is validated with
`cargo build --features bundled --offline` during release hardening, after
Cargo's Rust dependency cache has been populated.

## Examples

```bash
# API walkthrough (uses the real default backend)
cargo run --example basic

# Load a real sample config and run CPU processing
cargo run --example real_config --features bundled

# Verify real processing without external config files
OCIO_RS_LINK=dynamic cargo run --example native_smoke --features system
```

## Architecture

```text
ocio-rs/
├── ocio-sys/          C ABI bridge, Rust FFI declarations, native builds
├── src/               Safe Rust wrappers
├── tools/generator/   Header-based scaffolding for review, not a source of truth
├── tests/             Integration tests
└── benches/           Benchmarks
```

OpenColorIO owns the color algorithms and executes them in C++. The C ABI
bridge adapts C++ types, ownership and exceptions. Safe Rust adds lifetimes,
typed errors and buffer validation; ordinary CPU buffers are passed through
without a copy. GPU extraction returns shader code and resource data; the
application owns compilation, uploads and execution. Synchronous Rust hooks
are optional and are not on the ordinary descriptor extraction path.

## Compatibility

The baseline API works with OpenColorIO `>= 2.4.1, < 2.7`. API added in newer OCIO
versions is gated through additive `vX_Y` Cargo features; enabling one raises
the version requirement checked against the OpenColorIO resolved at build
time, failing with a clear error on mismatch.

| feature | OCIO API level | gates                                                        |
| ------- | -------------- | ------------------------------------------------------------ |
| (none)  | 2.4.1          | everything else                                               |
| `v2_5`  | 2.5.1          | hue-curve grading, interchange attributes, view/display list management, GPU uniform buffers and shader binding indexes |
| `v2_6`  | 2.6.0          | display/view aliases, color interop lookup, HDR compatibility, HMJ fixed function and CLF ID metadata |

`v2_6` implies `v2_5`. Even if the runtime is 2.6, the default Rust
interface is the baseline. `auto` with `v2_6` probes for an installed 2.6.x
and falls back to bundled 2.6.0 if probing fails. `system` never falls back;
`bundled` chooses the source build unless an explicit install prefix overrides it.
With native 2.5.0, the baseline interface remains available, but texture
insertion does not report a shader binding index: upstream returns a per-kind
texture index and does not provide the binding-query virtual methods added in
2.5.1. Enable `v2_5` with 2.5.1 or newer for the binding APIs.

The vendored 2.6.0 source includes a fix for an upstream multi-row GPU LUT
packing error; installed libraries and external source overrides do not
inherit it. For an unpatched external build with unknown LUT lengths, use
`GPUProcessor::try_extract_shader_info_checked` or
`validate_shader_texture_layout` before custom extraction. These conservative
checks generate shader resources twice, may reject non-LUT textures, and
require resource-generating state to remain unchanged between the probe and
extraction. Ordinary extraction retains native behavior.

Vendored OCIO per release:

| ocio-rs | OCIO   |
| ------- | ------ |
| 0.5.0   | v2.6.0 |
| 0.4.0   | v2.5.2 |
| 0.3.0   | v2.5.2 |
| 0.2.1   | v2.5.2 |
| 0.2.0   | v2.5.2 |
| 0.1.1   | v2.5.2 |
| 0.1.0   | v2.5.1 |

The [development guide](docs/DEVELOPMENT.md) describes the vendor pins and the
verification needed for an OCIO upgrade.

`main` is the default branch and release line. Development pull requests target
`develop`; releases are promoted from `develop` to `main`. See
[CONTRIBUTING.md](CONTRIBUTING.md) for checks and branch conventions.

See [STATUS.md](STATUS.md) for the current validation matrix and the remaining
release caveats for specific runtime paths.

## License

[BSD-3-Clause](LICENSE).

OpenColorIO is a trademark of the Academy Software Foundation. This project is not affiliated with ASWF.
