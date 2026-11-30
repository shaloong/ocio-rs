# Development guide

## Architecture

OpenColorIO implements the color algorithms. The maintained C++ bridge
(`ocio-sys/src/bridge.hpp` and `bridge.cpp`) exposes a C ABI for native
handles, calls and errors. `ocio-sys/src/lib.rs` declares that ABI in Rust.
The safe wrappers in `src/` manage ownership, lifetimes, error conversion and
buffer validation.

For GPU processing, OCIO generates shader code and describes resources. The
application compiles the shader, uploads textures and executes it. Rust hooks
borrow application state during one synchronous extraction. Use native creator
interop for persistent C++ virtual dispatch; keep renderer state in the application.

## Build configuration

`auto` (the default) probes for a compatible installation and otherwise builds
from source. `system` requires an installed library. `bundled` selects a
source build by default and takes precedence if Cargo unifies it with `system`.
With no backend feature or legacy override, an installed library is required.
For interface tests, use `--no-default-features --features stub`; Cargo must
not enable a real backend elsewhere in the same build.

| Setting | Effect |
| --- | --- |
| `PKG_CONFIG_PATH` | Adds search directories for `opencolorio.pc` or `OpenColorIO.pc`. |
| `OCIO_INSTALL_DIR` | Requests an installed library and adds the prefix's pkg-config directories. A prefix without a matching `.pc` file can use the conventional `include` and `lib` or `lib64` layout. |
| `OCIO_SOURCE_DIR` | Selects the tree to compile **when a source build is chosen**. With `bundled`, leave `OCIO_INSTALL_DIR` unset to use this tree. An invalid source path is an error. |
| `SYSTEM_DEPS_OPENCOLORIO_BUILD_INTERNAL` | With a source-capable backend: `auto` probes first, `always` builds source, `never` requires an installation. Explicit `system` stays strict; avoid combining `always` with an install prefix. |
| `OCIO_RS_LINK` | Prefers `static` by default. Use `dynamic` (aliases: `shared`, `dylib`) to select shared libraries. |
| `OCIO_RS_ENABLE_REAL` | Legacy backend selector. For scripts using `0`, migrate to explicit `stub` with default features disabled. |

Static installations need OCIO's link dependencies as well as its headers
and library. A shared-only Unix prefix can resolve dynamically even with
the static preference. For Windows DLL installations, select `dynamic`
and add runtime directories to `PATH`; bundled shared builds print the
directories. Building the included OCIO and dependencies uses their packaged
sources and does not need pkg-config.

When building an external OCIO 2.4.1 tree with CMake 4, older dependencies
may report “Compatibility with CMake < 3.5 has been removed”. Use CMake 3
or set `CMAKE_POLICY_VERSION_MINIMUM=3.5` for that build.

## OCIO version strategy

`third_party/OpenColorIO` pins the headers used by the generator and parity
checker. Bundled builds use `ocio-sys/vendor/OpenColorIO` (the submodule is a
fallback). The packaged source uses these pins:

| Dependency | Pinned source |
| --- | --- |
| OpenColorIO | [2.6.0](https://github.com/AcademySoftwareFoundation/OpenColorIO/releases/tag/v2.6.0) |
| Expat | [2.8.4](https://github.com/libexpat/libexpat/releases/tag/R_2_8_4) |
| yaml-cpp | [0.9.0](https://github.com/jbeder/yaml-cpp/releases/tag/yaml-cpp-0.9.0) |
| pystring | [1.1.4](https://github.com/imageworks/pystring/tree/v1.1.4) |
| Imath | [3.2.3](https://github.com/AcademySoftwareFoundation/Imath/releases/tag/v3.2.3) |
| minizip-ng | [4.2.2](https://github.com/zlib-ng/minizip-ng/releases/tag/4.2.2) |
| zlib | [1.4](https://zlib.net/) |

OCIO and minizip-ng use the same bundled classic zlib, including on hosts
with zlib-ng. On upgrades, recheck the local multi-row LUT fix in
`Lut1DOpGPU.cpp` (see [GPU LUT compatibility](../STATUS.md#gpu-lut-compatibility)).

### Updating the bindings

1. Update the submodule, packaged source and dependency pins. Compare the
   upstream `include/OpenColorIO/` headers with the previous tag.
2. From the repository root, run
   `cargo run --manifest-path tools/generator/Cargo.toml -- --check` to
   parse the headers without writing. The generator produces scaffolding;
   without `--check` it **overwrites** the three maintained bridge files.
3. Review native signatures, ownership, exceptions and enum values. The Cargo
   interface level controls available symbols; the actual native headers
   determine which signatures the bridge calls. Map renumbered native enums
   by name.
4. Keep minimum versions in `ocio-sys/build_support/compatibility.rs` and
   `ocio-sys/Cargo.toml` in sync. Gate declarations, wrappers, rustdoc and
   tests consistently with the corresponding `vX_Y` feature.
5. Build against the oldest supported headers and each newer interface level;
   test behavior and the extracted package. See [release validation](RELEASING.md#candidate-validation).

## Testing and performance

Use the [contributor checks](../CONTRIBUTING.md#local-checks) for a change and
the [CI matrix](../STATUS.md#continuous-integration) for platform coverage.
Native-dependent tests are marked ignored under `stub`. docs.rs builds with
`stub,v2_6` to document all supported interfaces.

Tightly packed F32 batches pass pixel storage directly to OCIO. Some strided
layouts need bounded scratch copies. Prefer batch methods to one call per
pixel. Use `cargo bench --features bundled --bench pipeline` to measure a
native pipeline, or the [CPU comparison tool](../tools/cpu-benchmark/README.md)
to compare Rust and direct C ABI calls to the same OCIO. For renderer changes,
use the [Vulkan validation tool](../tools/gpu-validation/README.md).
