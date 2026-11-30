# Migration guide

[中文](MIGRATION_zh-CN.md) · [Changelog](../CHANGELOG.md)

## 0.5.0

Update `ocio-rs` to `"0.5"`. If you depend on `ocio-sys` directly, update it
to the same version.

### Backend and version selection

The default changes from a test stub to native color processing. For a normal
application, remove `OCIO_RS_ENABLE_REAL=1` and leave default features enabled.
Cargo uses a compatible system OCIO (2.4.1 through 2.6.x) or builds the
included 2.6.0. Building the included sources requires C++17 and CMake 3.17+.

- **System packages and plugins:** Keep `system` if the application must use
  an installed library. With defaults disabled and no backend selected, the
  build also requires an installation.
- **Version-specific code:** Keep or add `v2_5` (minimum OCIO 2.5.1) or
  `v2_6` (minimum 2.6.0). These features work with automatic selection.
- **Custom sources:** Set `OCIO_SOURCE_DIR` with `bundled` and leave
  `OCIO_INSTALL_DIR` unset. A missing source directory is now a build error.
- **Stub tests:** Replace plain `--no-default-features` or
  `OCIO_RS_ENABLE_REAL=0` with `--no-default-features --features stub`.
  Run stub and native checks separately: Cargo unifies features, so
  `--all-features` would enable conflicting backends.

### Windows shared library lookup

The build no longer copies DLLs into Cargo's output directory. When linking
with `OCIO_RS_LINK=dynamic`, add the OCIO installation's `bin` and dependency
DLL directories to `PATH` before launching tests or applications.

### GPU creator policies

`PersistentPolicyCreator`, `ShaderCacheIdPolicy`, `ShaderClonePolicy`,
`ShaderTextureControl` and their dedicated C ABI functions have been removed.
Ordinary descriptor extraction and synchronous hooks are unchanged.

| If your code used a persistent policy to… | Use in 0.5 |
| --- | --- |
| Reuse Rust state | Keep the state in the application and pass it to `try_extract_with_hooks` on each call. |
| Select texture storage or bindings | Pass a closure to `try_extract_with_texture_control`; `ShaderTexturePolicy` remains available for one extraction. |
| Set a known cache ID | Supply it in `ShaderCreatorOptions` for that extraction. |
| Retain a native creator or override virtual `getCacheID()` / `clone()` | Import a C++ creator with `GpuShaderCreator::from_native_shared_ptr` and call `GPUProcessor::try_extract_to_creator`. The C++ ABI must match the linked OCIO. |

### Portable C character types

In direct `ocio-sys` calls and callbacks, change explicit C `char` types from
`i8` to `std::ffi::c_char`. This matches targets where C `char` is unsigned,
including Linux ARM64. Byte buffers remain `u8`.

## 0.4.0

### Merge-parameter override snapshots

`ConfigMergingParameters::{search_path, active_displays, active_views,
inactive_color_spaces, environment_var, environment_var_value}` now return
owned `CString` values instead of borrowed `&CStr` values. Use `.as_c_str()`
when a borrowed C string is required. OCIO's editable parameter copies share
their internal override configuration, so a mutation through another copy can
invalidate a borrowed pointer. The owned snapshots avoid that invalidation;
they do not change OCIO's shared-mutation behavior. The raw `ocio-sys` getters
retain their original pointer and synchronization contracts.

### Legacy GPU texture output pointers

The four low-level `ocio-sys` legacy GPU texture queries now type their name
and value outputs as pointers to pointers, matching their existing binary ABI
and actual behavior. Direct callers must pass `&mut *const c_char` or
`&mut *const f32` as appropriate instead of a pointer cast to a byte/float
buffer. This is a source-breaking correction for direct `ocio-sys` callers;
the high-level Rust texture APIs are unchanged. Returned pointers borrow the
descriptor's native storage and must not outlive or be invalidated by it. Prefer the
typed texture-info and borrowed-value APIs for new code. Oversized
pointer-encoded texture indices now report an error instead of narrowing.

### Fallible enum queries and dynamic cache IDs

`FixedFunctionTransform::try_style` and `GpuShaderDesc::try_language` report
native values unavailable at the enabled interface level. Their existing
infallible counterparts retain their compatibility fallbacks. In 0.4.0,
`ShaderCacheIdPolicy` supported dynamic cache IDs; see the migration above.

### Packed image pointer-step padding

Packed in-place, packed-to-packed and mixed planar conversions support unpadded
tails by splitting only the affected regions and copying at most a pixel at a
time. Tight forward RGBA retains the native fast path. A later regional failure
may leave earlier output modified.

### Extreme RGBA strides

RGBA byte strides above the native C++ `int` maximum are generally rejected instead of
being narrowed by OCIO's packed-layout optimization. This prevents extremely
large strides from being mistaken for tightly packed pixels. Supporting these
layouts without this conservative restriction requires a separate safe path.
The single-pixel float and packed-byte APIs normalize otherwise valid extreme
strides because no second pixel is accessed.

### Planar image padding

Positive-stride planar conversion and in-place APIs support unpadded planes by
splitting only necessary tail regions without copying image data. A failure in
a later region may leave earlier destination regions modified. Signed-stride
in-place processing, planar-to-planar and mixed packed/planar conversion also
support unpadded planes.

### Transform handle safety

`TransformHandle` is now sealed because safe external implementations could
forge pointers that the native bridge dereferences. Generic bounds and all
crate-provided transforms continue to work; replace custom implementations with
the provided concrete wrappers or the `Transform` enum. Raw native interop
remains available through explicitly unsafe low-level APIs.

### Logging callback synchronization

Safe logger installation and reset require native OpenColorIO 2.5.2 or later.
Earlier versions do not synchronize replacement with concurrent logging, so
these functions return an error without changing the logger. Applications able
to exclude all concurrent OCIO logging (including native users outside this
crate) may use the corresponding `unsafe` `_unchecked` functions instead.

### OpenColorIO 2.6

The supported native range is extended to `>= 2.4.1, < 2.7`. Enable `v2_6`
for the 2.6 API; it also enables `v2_5` and requires OpenColorIO 2.6.0 or
newer. Installing 2.6 does not enable this Cargo feature automatically. See the [GPU LUT compatibility note](../STATUS.md#gpu-lut-compatibility) for external builds.

### Processor thread confinement

`Processor`, `CPUProcessor`, `GPUProcessor`, and `GpuShaderDesc` no longer
implement `Send`. A dynamic-property handle may outlive the processor or shader
descriptor it came from, and OCIO does not synchronize all property access.
Build each pipeline on its owning worker thread rather than moving an existing
handle between threads. For a non-dynamic CPU processor, `try_into_static()`
validates it once and returns a `StaticCPUProcessor` that is `Send + Sync` and
can be shared, for example with `Arc`, without a lock in the pixel path.
Independent queries through the shared current config
isolate dynamic pipelines; static lookups still use OCIO's native cache. This
does not synchronize callers using raw C++ interop.

### Global configuration safety

Global configuration snapshot getters and global processor-cache flag helpers
now require `unsafe`. Coordinate calls with independent native OCIO users;
external proxies and custom-transform state retained by a snapshot also need
safe synchronization throughout the lifetime of that snapshot and its derived
objects. See the safety contracts on each function for native-copy and shared-handle lifetimes.

### Editable copies and callbacks

Config lookups for color spaces, looks, named transforms, view transforms,
contexts and rules return editable copies. Reattach edits to update a parent.
Use the corresponding `try_const_*` accessor to share read-only data.
Processor metadata getters also return editable copies. For a baker, use
`Baker::const_config` to read its configuration without copying it.

Explicitly install an edited global config with `try_set_current_config`.
If using `try_current_config_native_copy`, coordinate access to shared
group-transform children for the lifetime of the copy and derived handles.
With `try_const_current_config_shared`, synchronization covers the retained
global config and all derived handles.

Installing or resetting a process-global compute-hash callback requires
`unsafe`: exclude concurrent native file hashing while replacing it.
Update custom `ConfigIOProvider` implementations to return `Cow` and the fast
LUT hash as bytes. A custom `ShaderExtractionHooks::assemble` returns
`Option<String>`; return `None` to use the native assembler. Exhaustive
matches on `OcioError` must handle `MissingFile`.

For OCIOZ output, use `Config::archive_to_bytes()` or `archive_to_writer()`;
use `Config::serialize()` for YAML text.

## 0.3.0

`0.3.0` is a breaking release relative to `0.2.1`. Both `ocio-rs` and
`ocio-sys` move to 0.3 together. The supported native range is now
OpenColorIO `>= 2.4.1, < 2.6`; `v2_5` raises the minimum to 2.5.1.

### Select the backend and API level explicitly

```toml
[dependencies]
ocio-rs = { version = "0.3", features = ["system"] }
# For 2.5-only API: features = ["system", "v2_5"]
# For a source build: features = ["bundled"]
```

In 0.3, the default without backend features or legacy overrides was stub mode, which
does not process colors. `system` requires an installed compatible library;
`bundled` builds vendored sources and takes precedence when both are enabled.
Real backend failures are fatal. `OCIO_INSTALL_DIR` explicitly requests a real
installation; `OCIO_RS_ENABLE_REAL=0/1` remains a legacy override. When using a
distribution's shared library, set `OCIO_RS_LINK=dynamic` in the build environment.
Do not enable `bundled` in a downstream plugin that must use the system library.

Previously unconditional 2.5 APIs now require `v2_5`, including hue-curve
grading, interchange attributes, view/display list management, Vulkan GLSL
4.6, uniform-buffer access, and descriptor-set settings. This applies to both
safe wrappers and low-level FFI. Installing OCIO 2.5 does not enable the Cargo
feature automatically. Existing 2.5 users should opt in explicitly.

### GPU resource metadata

- `GpuTexture2D::binding_index` and `GpuTexture3D::binding_index` are now
  `Option<u32>`.
- `GpuUniform::buffer_offset` is now `Option<usize>`.
- `GpuShaderDesc::add_texture_2d` and `add_texture_3d` now return
  `Result<Option<u32>>`.

On OCIO 2.4, insertion still succeeds but binding indexes and uniform-buffer
offsets are unavailable. Handle `None` using your renderer's resource binding
strategy; do not interpret it as an OCIO error or assume a fabricated slot.
`Some(0)` is a valid binding index.

### Corrected native numeric values

`Interpolation::Default` and `Best` now use OCIO's `254` and `255` instead of
the invalid `5` and `6`. `OptimizationFlags` now uses the native bit positions
and compound presets. `PAIR_IDENTITY_EXPONENT` was removed because OCIO has no
corresponding flag; use an appropriate native flag such as
`PAIR_IDENTITY_GAMMA` only if that is the operation you intend to optimize.
Persist symbolic names or migrate stored numeric values before reusing them.
`OptimizationFlags::DEFAULT` now matches native `VERY_GOOD`; disabling
`FAST_LOG_EXP_POW` requests the more precise math path.

### Build and test integration

`Config::color_spaces()` and `looks()` now return actual comma-separated name
lists, including an empty string for an empty collection. Color-space lists
contain active entries in config order, following OCIO's `getColorSpaces`.
The old implementation
misinterpreted OCIO object handles as strings and leaked the color-space set.
Prefer `try_color_spaces()` / `try_looks()` to preserve query errors.

Installed discovery uses `system-deps` with pkg-config package names
`opencolorio` and `OpenColorIO`. Pure bundled builds no longer require
pkg-config on Windows. Vendored minizip-ng uses the bundled classic zlib even
on hosts that provide zlib-ng. Real-OCIO tests are reported as ignored in stub
mode; a successful stub run does not validate native runtime behavior.

## 0.2.0

This release aligned the wrappers with OCIO 2.5.2. For older call sites:

| Area | Migration |
| --- | --- |
| GPU resources | Use `textures_2d()`, `textures_3d()` and `uniforms()` for typed resources. `texture_values()` returns an owned vector. `clone_desc()` preserves configuration; extract shader resources into the new descriptor as needed. |
| Display and view transforms | Construct `ViewTransform` with a `ReferenceSpaceType` and specify `ViewTransformDirection` when reading or writing a transform. Use `DisplayViewTransform` for display/view mappings. |
| Config and metadata | Get `ProcessorMetadata` from `Processor::processor_metadata()`. Use `color_space_from_filepath_with_rule_index()` when the matched file rule matters. Registry `config_by_name()` returns a config; `config_yaml_by_name()` returns text. |
| Grading and LUTs | Read and write curve snapshots with `value()` and `set_value()`. Hue curves use `HueCurveType` and `HSYTransformStyle`. LUT lengths and grid sizes take integers. |
| Fixed functions | Migrate stored numeric `FixedFunctionStyle` values to OCIO 2.5.2 values. Pass parameters only to styles that accept them. |
| Output | Pass a file path to `Baker::bake()`. Use `GroupTransform::write_to_string()` for serialized transform text. |

For legacy numbered overloads and raw accessors, use the replacement named
in the method's deprecation notice. See the [changelog](../CHANGELOG.md) for
the release-by-release API history or the [archived migration guide](https://github.com/shaloong/ocio-rs/blob/v0.4.0/docs/MIGRATION.md#020) for the full 0.2 method list.
