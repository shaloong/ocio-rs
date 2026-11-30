# Migration Notes

## 0.5.0

`ocio-rs` and `ocio-sys` move to 0.5 together. The normal dependency is
`ocio-rs = "0.5"`; it does real processing with the baseline interface.

### Windows shared library lookup

Builds no longer copy DLLs into Cargo's shared output directory. For dynamic
linking on Windows, add the OCIO installation's `bin` and any dependency DLL
directories to `PATH` before running tests or applications.

### GPU creator policies

`PersistentPolicyCreator`, `ShaderCacheIdPolicy`, `ShaderClonePolicy`,
`ShaderTextureControl`, and their dedicated `ocio-sys` entry points have been
removed. Ordinary descriptor extraction and synchronous GPU hooks are unchanged.

- To reuse Rust state, keep it in the application and pass it to each
  `try_extract_with_hooks` call. For per-texture storage and binding decisions,
  pass a closure to `try_extract_with_texture_control`. `ShaderTexturePolicy`
  is still supported for a single extraction.
- For a known cache ID, pass it in `ShaderCreatorOptions` for that extraction.
  This does not implement a virtual cache-ID getter. If the same custom creator
  must survive multiple extractions or override `getCacheID()` or `clone()`,
  supply a C++ `GpuShaderCreator` via `GpuShaderCreator::from_native_shared_ptr`
  and use `GPUProcessor::try_extract_to_creator`. This requires a compatible OCIO
  C++ ABI and is not a drop-in pure-Rust replacement.

### Portable C character types

Low-level C `char` arguments, return values and callback pointers use
`std::ffi::c_char` instead of `i8`. Update explicitly typed `ocio-sys` callers
and callbacks accordingly. This preserves the native C ABI, including targets
where `char` is unsigned, such as Linux ARM64. Byte buffers remain `u8`.

### Backend and version selection

The default backend probes for compatible OpenColorIO `>= 2.4.1, < 2.7`,
then builds bundled 2.6.0 if none is found. Real build failures do not fall back to
stub behavior. Use `system` for strict system-library selection or `bundled`
to force a source build. With defaults disabled and no backend selected, the
system library is required.

To require an installed library, select `system`. To require the 2.6 interface
and keep automatic backend selection:

```toml
ocio-rs = { version = "0.5", features = ["v2_6"] }
```

The `v2_5` interface level similarly requires a native library of 2.5.1 or newer.
An invalid explicit source directory will no longer silently select vendor.

Test-only stub builds now require `default-features = false, features = ["stub"]`.
The `stub` feature conflicts with `auto`, `system`, and `bundled`, including
features unified by other dependencies. For existing test scripts using
`OCIO_RS_ENABLE_REAL=0`, disable default features; the explicit feature is
preferred. Consequently `--all-features` is not a valid backend combination;
test real and stub backends separately. docs.rs uses `stub` explicitly and does
not execute native OCIO.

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
newer. Installing 2.6 does not enable this Cargo feature automatically. See
the README for backend selection and external GPU LUT limitations.
The 0.3.0 section below describes that release's original compatibility range.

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
objects. The detailed global-configuration and native-copy contracts are
described in [Config processors and file rules](#config-processors-and-file-rules)
and in the API documentation.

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

The default without backend features or legacy overrides is stub mode, which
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

The sections below describe earlier releases, not the current backend contract.

## 0.2.0

`0.2.0` is the first broadly usable OCIO 2.5 cleanup release for `ocio-rs`.
It aligns the safe Rust layer with OpenColorIO 2.5.2 instead of preserving
previously generated compatibility shims that did not reflect real upstream
behavior.

`0.2.0` should be treated as a practical early-usable version: core OCIO 2.5
Rust bindings are broadly present, bridge-backed, and usable for early
adopters, while deeper edge-case reliability work continues into follow-up
releases. It is not yet claiming to be a drop-in replacement for every C++
OpenColorIO workflow or every edge-case production environment.

### GPU shader descriptors

`GpuShaderDesc` now exposes typed GPU resources:

- Use `textures_2d()` / `texture_2d(index)` for 1D/2D texture metadata and values.
- Use `textures_3d()` / `texture_3d(index)` for 3D texture metadata and values.
- Use `uniforms()` / `uniform(index)` for uniform metadata and current values.
- `texture_values(index)` now returns an owned `Vec<f32>`.
- `num_uniforms()`, `num_textures()`, `num_3d_textures()`, and binding-index APIs return concrete Rust integer types instead of pointer-shaped compatibility values.

The old pointer-shaped GPU descriptor methods were not reliable in real OCIO mode and should not be used by application code.

Bundled runtime validation now also exercises real shader extraction. In the
current Rust wrapper semantics:

- descriptor configuration such as language, function name, pixel name, and
  resource prefix round-trips through the safe API surface;
- extracted shader text, uniforms, and textures are validated through the
  structured accessors;
- `clone_desc()` preserves descriptor configuration, but it should not be
  treated as a guaranteed deep copy of already-extracted shader payloads.

### View transforms

`ViewTransform` is now modeled as OpenColorIO defines it:

- Create it with `ViewTransform::create(ReferenceSpaceType)`.
- Read/write the transform in a specific `ViewTransformDirection` with `transform(direction)` and `set_transform(transform, direction)`.
- Use category APIs: `has_category`, `add_category`, `remove_category`, `num_categories`, `category(index)`, and `clear_categories`.

Display/view/looks/rule helpers were removed from `ViewTransform`. Use `DisplayViewTransform` for display/view mappings.

### Processor metadata

`ProcessorMetadata` is now modeled as its own safe Rust wrapper instead of
being conflated with `FormatMetadata`. Use `Processor::processor_metadata()`
to obtain it; bundled coverage validates standalone file/look mutation plus
metadata extraction from a real processor.

Metadata obtained from `Processor::processor_metadata` is now an independent
editable copy. Use `try_const_processor_metadata` to share the native immutable
metadata without copying its entries.

Processor format-metadata getters now return independent editable trees. Use
`try_const_format_metadata` or `try_const_transform_format_metadata` to inspect
shared native metadata without copying; const child handles keep the processor
alive independently.

### Config processors and file rules

Color-space lookup on `Config` and `ColorSpaceSet` returns an independent
editable copy. To apply edits, register that copy back with the parent. For
shared read-only access without copying the native object, use
`try_const_color_space`; its `name` and `description` borrow native text, and
`create_editable_copy` creates an editable object on demand.

Transform getters on color spaces, looks, named transforms and view transforms
now return editable copies. Use the corresponding `try_const_transform` (or
`try_const_inverse_transform` on a look) for shared read-only access and direct
processor creation. Reassign editable copies to their parent to apply changes.

`Config::current_context` now returns an independent editable copy. Use
`try_const_current_context` for a shared read-only context; context text queries
return owned strings because the configuration can change the underlying state.

Global snapshot getters (`current_config`, `get_current_config`,
`try_current_config`, and `try_const_current_config`) and the global processor
cache flag helpers now require `unsafe`. OCIO's config copy reads lazy caches
that other native OCIO users may update through const handles. During each call,
the application must prevent independent native code from accessing a config
that may be current or mutating objects retained by it; a Rust-only lock cannot
synchronize independent C++ users.
Coordinate global cache-flag read/modify/write operations with other global
writes as well. OCIO may retain external IO proxies or custom-transform state
in a snapshot; throughout the lifetime of the snapshot and derived objects,
including any config installed from it, the caller must ensure those external
objects support concurrent use or synchronize access to them. Rust-managed IO
providers already require `Send + Sync`.

Global snapshot getters and safe setters detach mutable group-transform
children. `try_current_config_native_copy` makes OCIO's native editable copy
without detaching group children; its unsafe contract requires coordination of
those shared children for the returned config and derived handles' lifetimes.
For shared-global semantics without a snapshot copy,
`try_const_current_config_shared` is unsafe and its stronger synchronization
requirement lasts for the retained handle and any derived handles. Explicitly
install an edited config with `try_set_current_config`.

Config look, named-transform and view-transform getters return independent
editable copies. Register edits back into the config. For shared read-only
objects, use `try_const_look`, `try_const_named_transform`, or
`try_const_view_transform`.

Config file-rules and viewing-rules getters now return editable copies. Reattach
an edited copy with the respective setter. `try_const_file_rules` and
`try_const_viewing_rules` offer shared read-only access without a rules copy.

The high-level `Config::processor`, `Config::processor_with_context`, and `Config::processor_from_configs` wrappers now call the real OCIO processor APIs.

`Config::serialize()` returns `Result<Option<String>>` containing OCIO YAML.
OCIOZ archives are binary: use `Config::archive_to_bytes()` or
`Config::archive_to_writer()`. The deprecated text archive methods now return
an error for binary data rather than silently truncating it. The owned-output
methods return `Ok(None)` in stub mode and surface native errors.

`color_space_from_filepath_by_ref_type` has been replaced by:

```rust
let (color_space, rule_index) = config
    .color_space_from_filepath_with_rule_index(path)
    .expect("file rules should resolve a color space");
```

This matches OCIO's file-rule model and returns the matching rule index alongside the resolved color-space name.

The old `get_color_space_from_filepath_by_ref_type()` entry point remains only as a deprecated compatibility alias. Prefer `color_space_from_filepath_with_rule_index()` when you need file-rule resolution details, or `color_space_from_filepath()` when you only need the resolved color-space name.

### Grading and LUT transforms

`GradingPrimaryTransform::create(style)` and `GradingToneTransform::create(style)` now construct real OCIO transforms with the requested style. `value()` and `set_value()` copy real OCIO grading fields instead of returning default zero data.

`GradingRGBCurveTransform::create(style)` and `GradingHueCurveTransform::create(style)` now construct real OCIO transforms. Hue curves now use `HueCurveType` and `HSYTransformStyle`; they no longer reuse `RGBCurveType` or expose the non-OCIO `bypass_lin_to_log` helper. The `DynamicProperty::grading_hue_curve_*` methods use `HueCurveType` for the same reason.

`Lut1DTransform::set_length` and `Lut3DTransform::set_grid_size` now pass concrete integer values through the C ABI.

### Fixed functions and log camera

`FixedFunctionStyle` now matches the OpenColorIO 2.5.2 enum values exactly. Existing code that persisted integer enum discriminants must migrate those values instead of reusing old integer data.

`FixedFunctionTransform::create_with_params` now follows OCIO validation. Pass parameters only to styles that accept them, for example `FixedFunctionStyle::Rec2100Surround` with one gamma parameter.

`LogCameraTransform::create(lin_side_break_values)` now passes the break values into `LogCameraTransform::Create`; the argument is no longer ignored.

### Built-in configs

`BuiltinConfigRegistry::config_by_name` and `config_by_index` now return an actual `Config` created via `Config::CreateFromBuiltinConfig`.

Use `config_yaml_by_name` or `config_yaml_by_index` when you need the raw built-in YAML text.

### Baker output

`Baker::bake()` now truly treats its argument as a filesystem path in Rust space. The OCIO stream output is collected with `Baker::bake_to_string()` first and then written to disk by Rust. `bake_to_string()` returns `Result<Option<String>>`: `Ok(None)` is reserved for stub mode and OCIO bake failures are returned as `Err`.

The older ABI wiring passed a path pointer into an `ostream*` slot, which was not reliable in real OCIO mode.

### Group transform writing

`GroupTransform` now has a safe `write_to_string(&Config, format_name)` helper for OCIO's serialized transform output.

The old low-level `write(...)` entry point remains `unsafe` for callers that need to provide raw ABI objects directly.

### Grading curve values

`GradingRGBCurveTransform` and `GradingHueCurveTransform` now expose safe Rust value snapshots:

- Use `value()` to read the curve data into Rust structs.
- Use `set_value(&...)` to replace the curve data from Rust structs.

The old raw handle accessors are now explicitly named as raw/deprecated escape hatches instead of looking like the primary API.

### Raw ABI escape hatches

Several APIs that still require OCIO-owned external objects remain available, but are now explicitly marked as deprecated/raw escape hatches in the Rust layer instead of looking like ordinary safe wrappers.

This includes viewing-rules handles, config-IO proxy handles, legacy context-var pointer overloads, raw CPU image-descriptor entry points, and raw GPU shader-creator extraction.

Additional compatibility aliases such as `GradingPrimaryTransform::copy_value`, `GradingPrimaryTransform::set_value_from_f64`, `GradingToneTransform::copy_value`, and `GradingToneTransform::set_value_from_f64` are also deprecated in favor of the clearer `value()` / `set_value(...)` methods.

The same cleanup now applies to the remaining C-style compatibility entry points in processor wrappers. Prefer `CPUProcessor::apply_rgb_packed_bit_depth` / `apply_rgba_packed_bit_depth` with the `BitDepth` enum, `CPUProcessor::dynamic_property` / `has_dynamic_property_kind` with `DynamicPropertyType`, and the structured `GpuShaderDesc` accessors such as `uniform()`, `uniforms()`, `texture_2d()`, `textures_2d()`, `texture_3d()`, and `textures_3d()`.

On `Config`, the older `get_processor_v*` overload naming is also being phased out where clearer Rust names now exist. Prefer `processor()`, `processor_with_context()`, `processor_display()`, `processor_display_with_context()`, `processor_from_transform_default_direction()`, `processor_from_transform()`, `processor_from_transform_with_context()`, `processor_named_transform()`, `processor_named_transform_with_context()`, `processor_named_transform_name()`, and `processor_named_transform_name_with_context()`.

The same cleanup now applies to the long-lived transform metadata aliases. `format_metadata_v1()` / `format_metadata_v2()` and `GroupTransform::get_transform_v1()` remain available for compatibility, but should be treated as deprecated aliases for `format_metadata()` and `transform()`.

`GroupTransform` itself now follows the same naming style as the rest of the wrapper layer: prefer `transform(index)` over `get_transform()` / `get_transform_v1()`.

Processor and config enumeration wrappers are also converging on clearer Rust names. Prefer `Processor::optimized_processor_bitdepth()`, `Processor::optimized_cpu_processor_bitdepth()`, `GPUProcessor::extract_shader_info()`, `Config::num_color_spaces()`, `Config::color_space_name_by_index()`, `Config::num_named_transforms()`, and `Config::named_transform_name_by_index()` over the legacy `*_v1` compatibility aliases.

Display/view configuration is following the same pattern. Prefer `Config::default_view()`, `num_views()`, `view()`, `add_display()`, `add_display_view_detailed()`, `virtual_display_num_views()`, and `virtual_display_view()` over the older `get_*_v1`, `get_*_v2`, and `add_display_view_v1/v2` compatibility names unless you explicitly need those OCIO-shaped overloads.

The same applies to active-display and display-enumeration helpers: prefer `active_display()`, `active_view()`, `num_displays_all()`, `display_all()`, and `display_all_index()` over the old `get_active_*` and `get_*_all` names.

The multi-config processor overloads now have descriptive Rust names as well. Prefer `processor_from_color_spaces()`, `processor_from_configs_with_contexts()`, `processor_from_configs_with_interchange()`, `processor_from_configs_with_contexts_and_interchange()`, `processor_from_configs_to_display()`, `processor_from_configs_to_display_with_contexts()`, `processor_from_configs_to_display_with_interchange()`, and `processor_from_configs_to_display_with_contexts_and_interchange()` over the old `get_processor_v1` and `get_processor_from_configs_v*` numbering.

The same naming cleanup now applies to common lookup helpers. Prefer `color_space()`, `color_space_index()`, `look()`, `named_transform()`, `named_transform_index()`, `view_transform()`, `processor_to_builtin_color_space()`, and `processor_from_builtin_color_space()` over the older `get_*` variants when updating call sites for `0.2`.

Crate-level and utility entry points are following the same pattern. Prefer `current_config()`, `Config::config_io_proxy()`, `Context::config_io_proxy()`, `Baker::num_formats()`, `Baker::format_name_by_index()`, and `Baker::format_extension_by_index()` over the corresponding `get_*` compatibility names.

`GpuShaderDesc` is receiving the same treatment around lightweight value accessors. Prefer `uniform_value_count()`, `uniform_values_f32()`, `uniform_values_i32()`, `texture_value_count()`, `texture_3d_value_count()`, `texture_3d_values()`, and `texture_3d_shader_binding_index()` over the remaining `get_*` / `copy*` compatibility helpers when migrating `0.2` call sites.

Dynamic-property discovery is being normalized toward typed enums as well. Prefer `Processor::has_dynamic_property_kind()` and `CPUProcessor::has_dynamic_property_kind()` with `DynamicPropertyType` over raw integer-based checks when updating `0.2` call sites.

Bundled runtime validation now covers the common exposure path as well:

- `Processor::dynamic_property(DynamicPropertyType::Exposure)` exposes the
  dynamic value used to seed new `CPUProcessor` instances;
- each created `CPUProcessor` owns its own runtime dynamic-property state after
  creation and can drive actual CPU pixel results through
  `CPUProcessor::dynamic_property(...)`.

CPU execution helpers are now covered beyond smoke tests in bundled mode.
`CPUProcessor::apply_rgb(a)_pixels` and
`CPUProcessor::apply_rgb(a)_packed_bit_depth(..., BitDepth::F32, ...)` are
validated against real matrix processors, including stride-preserving behavior
for padded RGB/RGBA buffers.

Display/view metadata helpers are following the same path. Prefer `display_view_rule()`, `display_view_description()`, `default_view_transform_name()`, `virtual_display_view_transform_name()`, `virtual_display_view_color_space_name()`, `virtual_display_view_looks()`, `virtual_display_view_rule()`, and `virtual_display_view_description()` over the corresponding `get_*` forms.

The remaining view overloads now have descriptive Rust names as well. Prefer `default_view_with_color_space()`, `num_views_with_color_space()`, `view_with_color_space()`, `num_views_by_reference_space()`, and `view_by_reference_space()` over `get_default_view_v1`, `get_num_views_v1`, `get_view_v1`, `get_num_views_v2`, and `get_view_v2`.

The same treatment now applies to `Config` helpers that require external OCIO config, interchange, view, or virtual-view descriptor pointers. They remain available for ABI interop, but are no longer presented as normal Rust-native APIs.

### Bundled builds

Bundled Windows builds now force a Release CMake profile and link against Release transitive libraries where available. This avoids Debug CRT mismatches when Rust tests run against the bundled OCIO build.

The 0.2 release packaged the OpenColorIO source tree and transitive dependencies
for offline bundled builds. See the 0.5.0 section above for the current backend
selection and optional GPU metadata contracts.

### Legacy GPU optimization

`Processor::optimized_legacy_gpu_processor()` remains available for OCIO's older LUT-baking GPU path, but it is now deprecated in the Rust API. Prefer `optimized_gpu_processor()` or `default_gpu_processor()` for OCIO 2.5 workflows.
