# Compatibility and testing

Version 0.5 supports OpenColorIO 2.4.1 through 2.6.x. See the
[README](README.md#choosing-an-api-level) for Cargo features and the
[development guide](docs/DEVELOPMENT.md#ocio-version-strategy) for bundled dependencies.

### Bundled OCIO by crate version

| ocio-rs | Bundled OCIO |
| --- | --- |
| 0.5.0 | 2.6.0 |
| 0.1.1 through 0.4.0 | 2.5.2 |
| 0.1.0 | 2.5.1 |

## GPU LUT compatibility

The bundled 2.6.0 source fixes a packing error when OCIO stores certain 1D LUTs
across multiple rows of a GPU texture. If you link an installed library or
build from your own sources, check whether they include this fix.

With an unpatched library and unknown LUT lengths, use
`GPUProcessor::try_extract_shader_info_checked`. For custom Rust extraction,
call `validate_shader_texture_layout` first and keep the processor and
resource settings unchanged until extraction finishes. These checks generate
resources an extra time and can reject non-LUT textures. Ordinary extraction
uses OCIO's native path.

On native OCIO 2.5.0, adding a texture succeeds but returns no shader binding
index. Binding queries require OCIO 2.5.1 or later and the `v2_5` feature.

## Continuous integration

| Coverage | Trigger |
| --- | --- |
| Stub tests on Linux x64/ARM64, Windows x64 and macOS ARM64; Ubuntu format, lint, documentation, parity and packaging checks | Pushes to main/develop, PRs, scheduled and manual runs |
| Installed OpenColorIO 2.4.x on Fedora | Pushes to main/develop, PRs, scheduled and manual runs |
| Representative native OpenColorIO 2.6 behavior | Pull requests |
| Automatic fallback to bundled OCIO with system zlib-ng on Arch, including the 2.6 interface | Pull requests, scheduled and manual runs |
| Bundled builds on Linux x64/ARM64, macOS Intel/Apple Silicon and Windows x64/ARM64; exact 2.4.1 and 2.5.1 minima; full 2.6 interface and installed-library checks | Scheduled and manual runs |
| Release packaging and offline bundled audit | Manual |
| Stub bridge AddressSanitizer | Manual |

Performance measurements are separate from CI. The [CPU comparison tool](tools/cpu-benchmark/README.md)
uses the same linked OCIO in the Rust and C++ paths. The [GPU tool](tools/gpu-validation/README.md)
compares real Vulkan execution with CPU output on a local adapter.

Stub tests check the Rust API and bridge without running OCIO. The parity
checker compares symbol names; native tests exercise processing behavior.
See the [release checklist](docs/RELEASING.md) for candidate validation.
