# ocio-rs

[![CI](https://github.com/shaloong/ocio-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/shaloong/ocio-rs/actions)
[![crates.io](https://img.shields.io/crates/v/ocio-rs)](https://crates.io/crates/ocio-rs)
[![docs.rs](https://img.shields.io/docsrs/ocio-rs)](https://docs.rs/ocio-rs)
[![license](https://img.shields.io/crates/l/ocio-rs)](LICENSE)

Rust bindings for [OpenColorIO](https://opencolorio.org/). Load a color
configuration, build a processor, and apply it to pixels on the CPU or extract
shader code and textures for your renderer.

[中文](docs/README_zh-CN.md) · [API reference](https://docs.rs/ocio-rs) · [Upgrading to 0.5](docs/MIGRATION.md#050)

## Getting started

```toml
[dependencies]
ocio-rs = "0.5"
```

Use color-space names or roles defined by your config:

```rust
use ocio_rs::{Config, Result};

fn convert(config: &Config, rgba: &mut [f32; 4]) -> Result<()> {
    let processor = config.processor("scene_linear", "srgb_texture")?;
    processor.default_cpu_processor()?.try_apply_rgba(rgba)
}
```

Load a config with `Config::from_file(path)`. For an image or stream of frames,
reuse the CPU processor and pass pixels in batches. From a repository checkout,
run `cargo run --example native_smoke` to try a matrix transform without a config file.

## Building

The default (`auto`) uses an installed OpenColorIO in the range
`>= 2.4.1, < 2.7` if discovered; otherwise it builds the included 2.6.0.
Building the bridge requires a C++17 compiler. Building the included sources
also requires CMake 3.17 or newer.

| Use case | Cargo features |
| --- | --- |
| Use the system library if available | Default |
| Require an installed OCIO, e.g. for a distribution package or host plugin | `system` |
| Build the included OCIO from source | `bundled` |
| Compile against a test stub without color processing | `stub`, with default features disabled |

System discovery uses `pkg-config`. To select a specific installation, set
`OCIO_INSTALL_DIR` to its prefix; this requests an installed library even
with `bundled`. For shared linking, set `OCIO_RS_LINK=dynamic` and make the
runtime libraries available to the loader. On Windows, add the installation's
`bin` and dependency DLL directories to `PATH`. See the
[build reference](docs/DEVELOPMENT.md#build-configuration) for source overrides
and feature precedence.

## Choosing an API level

The default Rust API targets OCIO 2.4.1. To use interfaces from a newer
version, enable the corresponding Cargo feature:

| Feature | Minimum OCIO | Examples |
| --- | --- | --- |
| `v2_5` | 2.5.1 | Hue curves, GPU uniform buffers and shader binding indices |
| `v2_6` (includes `v2_5`) | 2.6.0 | Display/view aliases, HDR compatibility, ACES RGB↔HMJ |

For example, `features = ["v2_6"]` with the default backend uses an installed
2.6.x if available and otherwise builds 2.6.0. With `["system", "v2_6"]`, an
installed 2.6.x is required.

For GPU extraction with an external OCIO build, see the
[multi-row LUT compatibility note](STATUS.md#gpu-lut-compatibility).

## Project links

[Migration guide](docs/MIGRATION.md) · [Changelog](CHANGELOG.md) ·
[Tested platforms](STATUS.md) · [Contributing](CONTRIBUTING.md)

[BSD-3-Clause](LICENSE). OpenColorIO is a trademark of the Academy Software
Foundation. This project is not affiliated with ASWF.
