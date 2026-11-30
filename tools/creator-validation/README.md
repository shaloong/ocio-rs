# Native C++ interop check

Use this manual fixture when changing the bridge for C++ subclasses or
native ownership. Build it against a matching static OCIO installation:

```powershell
$env:OCIO_INSTALL_DIR = 'C:\path\to\ocio-install'
$env:OCIO_RS_LINK = 'static'
cargo run --locked --manifest-path tools/creator-validation/Cargo.toml
```

Add `--features v2_5` with OCIO 2.5.1 or later to check shader binding
configuration and hue properties. The fixture checks header/runtime version
agreement and exercises these boundaries:

- Custom `GpuShaderCreator` and `ConfigIOProxy` subclasses: virtual calls,
  cloning, retained ownership, shader extraction and binary config I/O.
- Native image descriptors: packed and planar layouts, irregular channel
  offsets and errors while querying a descriptor.
- Grading and exposure properties: native field values, missing curves and
  exceptions passed to Rust, including exceptions with empty diagnostics.

For shader execution on hardware, use the [GPU validator](../gpu-validation/README.md).
