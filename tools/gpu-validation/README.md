# Vulkan GPU validation

Compare OCIO 2.6 shaders executed on a physical Vulkan GPU with the OCIO CPU
processor. Run from the repository root:

```sh
cargo run --locked --manifest-path tools/gpu-validation/Cargo.toml
```

The tool requires a C++17 compiler and a physical adapter with filterable
32-bit float textures. By default it builds bundled OCIO (CMake 3.17+).
Set `OCIO_INSTALL_DIR` to use an installed 2.6, or `OCIO_SOURCE_DIR` to build
a different 2.6 source tree. Its Cargo workspace and GPU dependencies are
separate from the library.

| Cases | What is compared |
| --- | --- |
| Matrix and exposure | Pixel values, including dynamic uniform updates on the same compiled pipeline. |
| LUTs | Native 1D textures, 1D LUTs stored as 2D textures, and 3D LUTs with linear and tetrahedral interpolation. |
| ACES RGB↔HMJ | Forward and inverse transforms with highlight and negative-channel inputs. |
| Rust extraction hooks | Rewritten shader fragments, custom final assembly, and mixed descriptor-owned and externally managed textures and uniforms. |

wgpu/Naga validates the generated GLSL. For its compute stage the tool splits
combined samplers into separate bindings, uses explicit LOD 0 and expands RGB
texels to RGBA. Each case reports the maximum difference from CPU output.
The tool exits nonzero for unavailable hardware, shader or resource errors,
or differences above tolerance: `1e-5` for most analytic cases, `2e-5` for
inverse HMJ, `1e-6` for tetrahedral LUTs and `5e-3` for hardware-filtered LUTs.
