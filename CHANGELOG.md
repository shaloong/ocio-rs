# Changelog

All notable changes to `ocio-rs` will be documented in this file.

The format is based on Keep a Changelog, and this project follows Semantic
Versioning as closely as practical for a still-maturing binding crate.

## [0.5.0]

### Highlights

- Default to a real backend. Probe installed OCIO at the selected interface
  level, otherwise build the vendored 2.6.0 and its pinned dependencies.
- Verify native builds on Linux, macOS and Windows, including Linux ARM64,
  Apple Silicon and Windows ARM64 in the existing scheduled matrix.
- Add metadata-only 3D texture queries and native byte paths for config files.

### Breaking changes

- Explicitly disable default features for test-only stub builds. Stub never
  performs color processing and cannot be combined with a real backend.
- Remove persistent Rust GPU creator policies and their dedicated C entry
  points. Ordinary shader extraction, synchronous hooks and C++ creator
  interop remain available.
- Use the platform C `char` type in `ocio-sys`. On Windows, dynamic builds
  no longer copy runtime DLLs into Cargo output directories.

### Fixes and performance

- Check native LUT transfer capacities and preserve size-query errors.
- Keep per-build header and library selection aligned and separate host
  tool discovery from target linking.
- Avoid unnecessary global config copies for cache flag queries and success-path
  error reads for RGB pixel processing.

See the [migration guide](docs/MIGRATION.md#050) for upgrade examples.

## [0.4.0] - 2026-11-20

### Breaking safety changes

- Global configuration snapshot getters and processor-cache flag helpers now
  require `unsafe` and coordination with independent native OCIO users.
- `TransformHandle` is sealed, and safe logger replacement requires native
  OpenColorIO 2.5.2 or newer.
- Merge-parameter override getters return owned `CString` snapshots; legacy
  raw GPU texture queries use pointer-to-pointer output types.
- `Baker::config` now returns an independent editable copy instead of a
  mutable alias to OCIO's read-only internal config. `Baker::const_config`
  shares the read-only native configuration without that copy.
- Installing or resetting the process-global compute-hash callback is now
  `unsafe`: OCIO does not synchronize hash function replacement with file hashing,
  so callers must ensure process-wide exclusion during updates.
- Processor, CPU/GPU processor, and GPU shader descriptor handles are no longer
  `Send`: OCIO dynamic properties can remain live independently and are not
  synchronized. Create independent pipelines on the threads using them.
- Global const-config processor queries isolate dynamic pipelines to avoid
  sharing mutable dynamic properties between independent callers. Static
  pipelines continue to use the native processor cache.

- Add unified GPU shader hooks for rewriting OCIO code fragments alongside resource and lifecycle callbacks.

- Expose synchronous begin, finalized, and end notifications for custom GPU shader extraction.

- Reduce FFI and shared-ownership overhead on successful F32 RGBA pixel and batch processing; preserve native error propagation.
- Add an isolated direct-C++ versus safe-Rust CPU benchmark for single pixels and packed batches.

- Add an isolated Vulkan hardware validation tool comparing GPU matrix, dynamic exposure, 1D/3D LUT (linear and tetrahedral), and OCIO 2.6 RGB↔HMJ output against OCIO CPU results.

- Report uniform registrations, descriptor indices, and version-appropriate buffer layout to custom GPU shader resource callbacks during extraction.

- Borrow generated GPU shader text directly from OCIO without allocating.

- Allow replacing a group transform's child in place using the native mutable child slot.

- Expose OCIO's standard roles, environment-variable names, metadata keys and config path identifiers as allocation-free Rust constants.

### Breaking changes

- `ConfigIOProvider::fast_lut_file_hash` returns bytes rather than UTF-8 text,
  matching OCIO's length-bearing native hash values.
- `ConfigIOProvider` now returns `Cow` values, allowing borrowed data without
  a Rust-side clone; providers generating values dynamically may return owned data.
- `ShaderExtractionHooks::assemble` now returns `Option<String>`: `None`
  delegates to OCIO's native assembler, including Vulkan uniform blocks.

### Added

- Expose native reference-space and visibility filters for color-space and
  named-transform enumeration on `Config`.
- Offer spline point-list constructors with deferred native validation, while
  retaining the existing eagerly validated convenience constructors.
- Retain read-only grading splines through native shared ownership, independently
  of the parent curve set and without copying spline data.
- Borrow read-only RGB and hue child splines without copying their native data.
- Bake directly to a Rust `Write` with bounded native buffering, or obtain
  lossless bytes in memory without treating output as a C string.
- Expose OCIO's diagnostic stream output for application helpers and merging
  parameters as owned Rust strings.
- Detect direct reentrant logging operations from OCIO logging callbacks and
  expose `try_logging_level` to report the error instead of deadlocking.

- Allow custom GPU creator cache IDs without invoking Rust from OCIO's
  `noexcept` cache-ID getter.
- Customize GPU uniform registration, retain thread-confined native getters,
  and optionally combine external uniform management with streamed textures.
- Register existing native dynamic properties on GPU descriptors and connect
  exposure, contrast, or gamma directly to live native double uniforms.
- Expose the OCIO 2.4 combined shader-declaration API, with a non-Vulkan
  compatibility mapping for newer native versions.
- Convert between packed and planar image layouts without copying pixels,
  including signed strides, bit-depth changes, and independently optional alpha.
- Share non-dynamic CPU processors across threads through the once-validated
  `StaticCPUProcessor`, with no additional per-pixel synchronization.
- Expose native OCIO enum/string conversions and direction and bit-depth
  utilities, including cross-version GPU and fixed-function enum mapping.
- Share immutable processor format-metadata trees with borrowed strings and
  independently owned child views.
- Share read-only processor metadata with borrowed file and look names.
- Access the process-global current config as a shared immutable native object,
  including direct processor, color-space and context queries.
- Inspect shared look, named-transform and view-transform metadata without
  cloning the object; resolve named transforms using native inverse fallback.
- Share and query native file rules and viewing rules without cloning them;
  rule strings borrow their immutable native owner.
- Share read-only looks, named transforms and view transforms from a config,
  and access their native child transforms without making editable copies.
- Share a configuration's read-only context without cloning it; use it directly
  for named color-space or shared-transform processors.
- Share immutable child transforms and use them directly to create processors,
  with explicit copying when editing is required.
- Construct processors directly from editable or shared read-only color-space
  objects, with optional explicit context, and copy transforms for editing.
- Expose native color-space set union, intersection, difference and name-based
  equality, retaining read-only operation results without an extra copy.
- Look up shared read-only color spaces from configurations and sets without
  copying the native object; borrow names and descriptions without allocation.
- Inspect read-only color-space metadata, aliases, categories, bit depth and
  allocation settings, with borrowed strings and caller-owned parameter buffers.
- Process and convert packed images in native RGB, BGR, RGBA, BGRA, and ABGR
  order with checked channel spacing and signed pixel and row strides.
- Preserve OCIO's missing-file exception as `OcioError::MissingFile`, so callers
  can distinguish it from other runtime errors. Exception types for particular
  failures may vary by native OCIO version. This adds
  an enum variant and changes the error variant for those failures; exhaustive
  matches must be updated.
- Create color spaces in either scene or display reference space.
- Create an empty editable config separately from OCIO's raw fallback config.
- Construct native identity 1D and 3D LUTs with explicit sizes and half-domain mode.
- Supply configs and LUTs on demand through thread-safe Rust ConfigIOProxy providers.
- Process planar F32 image channels in place through native OpenColorIO.
- Support checked positive row and pixel strides for planar F32 processing.
- Support planar native-depth byte channels and explicit CPU processor bit depths.
- Convert separate packed RGB/RGBA buffers between native input and output bit depths.
- Convert separate planar RGB/RGBA buffers between native input and output bit depths.
- Process and convert planar RGB/RGBA buffers with checked signed byte strides.
- Borrow a native GPU shader creator from a Rust descriptor for C++ interop.
- Read current GPU uniform values into caller-provided buffers without Rust
  allocations, including live dynamic-property updates.
- Read native double uniform values without reducing precision to GPU `f32`.
- Read native boolean uniform values without converting them to floats.
- Register live, thread-safe Rust scalar, float3, and array uniform getters
  with native shader descriptors.
- Borrow GPU LUT texture values directly from OCIO for upload without copying.
- Customize GPU shader assembly in a synchronous Rust callback while
  preserving OCIO-owned textures and dynamic uniforms on OCIO 2.4 and newer.
- Inspect native LUT textures during shader extraction and optionally assign
  custom texture bindings on OCIO 2.5 and newer.
- Expose independently owned native grading B-spline curves, including
  2.5 spline-type constructors and editing.
- Expose native RGB and hue grading curve sets, their editable constituent
  curves, transform value exchange, and hue curve-only drawing mode.
- Construct grading splines and curve sets from borrowed native curve data.
- Exchange complete native grading curve objects with dynamic properties,
  including hue curve-only drawing state.
- Add complete eight-curve hue grading snapshots while preserving the legacy
  four-curve snapshot API.
- Expose complete dynamic hue-property snapshots, including all eight curves.
- Update all eight dynamic hue curves in one validated native commit.
- Bind native monitor profile enumeration and add OCIOM parsing coverage.
- Bind the native color-space menu and mixing helpers. Menu text borrows
  native storage and mixing sliders borrow their manager.
- Bind the legacy viewing pipeline and its optional correction stages,
  context-aware processing, and dynamic display-view identity helper.
- Support OpenColorIO 2.6 with the existing baseline and `v2_5` Rust APIs.
  Opt in to the new API with `v2_6`. The default bundled source remains 2.5.2;
  use an installed 2.6 library or point `OCIO_SOURCE_DIR` at 2.6.0.

### Fixed

- Reject non-F32 CPU processors for safe single-pixel RGB/RGBA calls before
  modifying the input; OCIO requires F32 but does not enforce this constraint.
- Return `None`, as documented, for missing canonical/display/view names and
  out-of-range color-space, display, and look indices rather than returning
  an empty string.

- Legacy raw grading-curve value handles now contain independent editable
  snapshots instead of mutable aliases to OCIO's read-only curve values.
- `Baker::bake` writes the full native byte output; `bake_to_string` now reports
  invalid UTF-8 instead of silently truncating or replacing data.
- Synchronize shared in-memory config I/O proxy access and retain immutable LUT
  snapshots across concurrent reads and replacements.
- Report missing custom-provider LUTs consistently when copying into a caller
  buffer, and store one canonical in-memory payload per normalized path.
- Default shader hooks now preserve native shader assembly, including Vulkan
  uniform blocks, instead of concatenating incomplete shader sections.
- Drop replaced logging and hash callback captures outside internal locks, so
  their destructors can safely reenter callback management.
- Processor format-metadata getters now return independent editable deep copies
  instead of mutable aliases to native const data. This changes prior mutation
  behavior; use shared const metadata for no-copy inspection.
- Processor metadata getters now return editable copies rather than exposing
  writable aliases to native const processor state. This changes code that
  relied on mutating metadata through a processor-returned object.
- `current_config` now returns an independent editable copy rather than a
  mutable alias of OCIO's process-global const config. Install edited copies
  explicitly; this changes the prior mutation behavior.
- Config file-rules and viewing-rules getters now return independent editable
  copies, rather than mutable aliases of OCIO-owned const rules. Reattach edits
  to apply them; this changes the prior mutation behavior.
- Config look, named-transform and view-transform getters now return editable
  copies instead of writable aliases to OCIO-owned const objects. Register an
  edited copy to apply changes; this changes the previous mutation behavior.
- Return an independent editable context from `Config::current_context` instead
  of exposing the configuration's native const context as writable. Existing
  code that mutated the returned context to change the config must be updated.
- Editable transform getters on color spaces, looks, named transforms and view
  transforms now return independent copies instead of writable aliases to OCIO
  const objects. Reassign a modified copy to update its parent; this changes
  code that relied on mutating the previously returned alias.
- Return independent editable color-space copies from config and set lookups.
  Previously these exposed OCIO-owned const objects as mutable, allowing edits
  that bypassed parent configuration or set invariants. To apply an edit,
  add the modified copy back to the parent. Each lookup now allocates a copy;
  this changes the behavior of code that relied on mutating the returned object.
- Accept the documented native `GpuShaderCreator*` in raw GPU extraction without
  treating it as an internal bridge handle or taking ownership.
- Match OCIO's default processor-cache flags and reject the unsupported trace
  logging level instead of silently passing it to native code.
- Reject overflowing GPU texture dimensions before calculating buffer sizes or
  passing pixel data to the native library.
- Map GPU texture dimension discriminants to OpenColorIO's native 1D and 2D values.
- Match native environment-loading mode values, so selecting `LoadAll` actually
  loads the process environment.
- Reject planar row strides that violate native descriptor requirements before
  OpenColorIO can overflow its stride arithmetic.
- Compile dynamic hue curve updates with OpenColorIO 2.5's reference signature.

- Preserve the HSY fixed-function style mapping when built with OpenColorIO 2.6.

## [0.3.0] - 2026-10-23

### Breaking

- Support OpenColorIO `>= 2.4.1, < 2.6` as the baseline, with previously
  unconditional 2.5-only API now requiring the additive `v2_5` feature
  (`>= 2.5.1, < 2.6`)
- GPU texture binding indexes and uniform offsets are now `Option` metadata;
  manual texture insertion returns `Result<Option<u32>>`
- Remove the nonexistent `OptimizationFlags::PAIR_IDENTITY_EXPONENT` constant
  and correct optimization bit positions and presets to match native OCIO

### Added

- Explicit `system` backend feature for installed OpenColorIO, including
  distribution and GStreamer plugin consumers
- Build-configuration regression coverage for installed prefixes, legacy
  installations without pkg-config metadata, bundled `auto` fallback, and
  system-installed static OpenColorIO dependencies

### Changed

- Installed OpenColorIO discovery now uses `system-deps`, accepts the supported
  `>= 2.4.1, < 2.6` ABI range, and recognizes both `opencolorio` and the upstream
  `OpenColorIO` pkg-config package name
- Weekly/manual bundled CI now validates Linux, macOS, and Windows
- Default backend selection is deterministic stub mode without a backend
  feature or explicit legacy override; real backend failures never become stubs
- Document the 0.3 migration, system/shared usage, and release branch synchronization

### Fixed

- `Config::color_spaces()` and `looks()` now enumerate names through typed
  accessors instead of interpreting object handles as C strings; the temporary
  color-space set is released, and fallible `try_*` list queries are available
- `Interpolation::Default` and `Best` now send OCIO's valid `254` and `255` values
- Windows bundled builds no longer require a pkg-config executable
- Keep AddressSanitizer instrumentation on the explicit Linux target instead
  of instrumenting host proc-macro crates
- Vendored minizip-ng consistently uses bundled classic zlib even on zlib-ng hosts
- Report real-OCIO tests as ignored in stub mode instead of counting early returns
  as successful native tests
- `OCIO_INSTALL_DIR` once again supports custom pkg-config prefixes and the
  legacy `include`/`lib` directory layout, including extension dependency and
  Windows runtime-library directories
- `SYSTEM_DEPS_OPENCOLORIO_BUILD_INTERNAL=auto` now reaches the registered
  bundled source fallback instead of failing because its metadata and closure
  keys did not match
- Static system OpenColorIO builds now link the transitive expat, yaml-cpp,
  Imath, pystring, minizip-ng, zlib, and macOS framework dependencies
- Windows stub builds no longer compile bundled-only helpers and imports,
  keeping strict no-default-features Clippy clean

## [0.2.1] - 2026-07-15

### Added

- Safe `Config` static-query APIs for builtin/interchange color-space
  identification and display/virtual-view comparisons, with OCIO exceptions
  surfaced as `Result`
- Global `resolve_config_path` and `extract_ocioz_archive` helpers backed by
  OCIO 2.5, including explicit stub-mode rejection for archive extraction
- Global OCIO logging and explicitly `unsafe` environment-variable helpers;
  the latter retain OCIO's documented process-wide synchronization requirement
- A safe process-global logging callback with Rust-owned lifetime management,
  serialized updates, and panic isolation at the OCIO FFI boundary
- A safe, length-aware process-global compute-hash callback that preserves
  binary `std::string` values and isolates Rust panics at the OCIO FFI boundary
- Typed Context resolution helpers that return the OCIO context variables used
  during string or file-location expansion without exposing raw handles

### Fixed

- Context search-path and string-variable counts now expose fallible `try_*`
  variants, distinguishing bridge failures from a legitimate zero count
- Color-space, look, and view-transform interchange-attribute getters now
  expose invalid-name OCIO errors through their `try_*` APIs
- Deprecated raw `Config` static-query entry points now retain bridge errors,
  and their pointer ownership contracts match the ABI they actually accept
- File and viewing-rule name lookups now expose missing-rule OCIO errors
  through `try_index_for_rule`, without changing their legacy lookup fallbacks
- Built-in config recommendation queries now preserve OCIO invalid-index
  errors through a fallible API, and registry wrappers release their bridge
  handles on drop
- GPU shader descriptor uniform and texture lookups now preserve OCIO
  out-of-range errors through their `try_*` APIs
- Make `FormatMetadata` child wrappers resilient to OCIO sibling-vector
  reallocation while preserving live parent/child mutations
- Display instantiation from monitor names and ICC profiles now has fallible
  Config APIs that retain OCIO exceptions instead of silently returning a
  sentinel index
- Single-entry LUT1D/LUT3D reads now use direct, fallible bridge calls instead
  of copying the complete LUT; full-LUT reads validate allocation sizes before
  allocation

- CPU pixel-buffer helpers now reject short/default strides, C++ `ptrdiff_t`
  byte-stride overflows, and misaligned multi-byte packed slices before
  passing Rust-owned data to OCIO
- Config display, view, role, virtual-display, and active-list queries now
  expose fallible `try_*` variants that preserve bridge failures; transform
  getters and unknown future transform type tags also avoid silently losing
  bridge errors or owned handles
- Config lookup/default/file-rule queries and `FileRules` string getters now
  expose fallible `try_*` variants, so invalid indices and C++ bridge failures
  are distinguishable from ordinary missing values
- `Context` cache, path, string-variable, and file-resolution queries now
  preserve C++ exceptions through fallible `try_*` APIs
- `ColorSpaceSet` name and object lookups now distinguish bridge failures from
  absent color spaces through fallible `try_*` APIs
- Config metadata and cache-id queries now preserve bridge failures through
  fallible `try_*` APIs, including context-specialized cache identifiers
- Built-in config registry name, YAML, and by-name config queries now preserve
  bridge failures through fallible `try_*` APIs
- Built-in transform registry style and description queries now preserve bridge
  failures through fallible `try_*` APIs
- `ConfigIOProxy` config-text and fast-LUT-hash queries now preserve bridge
  failures through fallible `try_*` APIs
- `ViewingRules` string queries now preserve invalid-index and bridge failures
  through fallible `try_*` APIs
- Owned-handle creation and copy paths for Config, FileRules, ViewingRules,
  ColorSpace, and Look now retain C++ exceptions for their Rust `Result` APIs
- Processor CPU/GPU optimization paths plus ViewTransform and Baker handle
  creation now retain C++ exceptions for their Rust `Result` APIs
- Matrix transform factory helpers now retain C++ exceptions for their Rust
  `Result` APIs
- `GroupTransform::try_transform` now distinguishes OCIO index errors from a
  missing transform while preserving compatibility with `transform`
- `ColorSpace::category_by_index` exposes the full authored category list
  instead of limiting safe callers to the first category

## [0.2.0] - 2026-07-02

### Added

- Broad OCIO 2.5 safe-wrapper and bridge parity, covering `Config`,
  `Context`, `Processor`, `CPUProcessor`, `GPUProcessor`, `GpuShaderDesc`,
  `DynamicProperty`, `FormatMetadata`, `ProcessorMetadata`, `ViewingRules`,
  `Baker`, `GroupTransform`, `NamedTransform`, `ColorSpace`, `ColorSpaceSet`,
  and the full OCIO 2.5 transform family with real bridge-backed behavior
- Bundled runtime validation for `DynamicProperty` interactions across
  `Processor` and `CPUProcessor`, including per-`CPUProcessor` dynamic state
  isolation and CPU pixel execution for exposure, grading, and matrix paths
- Bundled runtime validation for `GpuShaderDesc` extraction: shader text,
  uniforms, textures, descriptor configuration, dynamic-property access,
  manual shader-text assembly, and manual texture/uniform insertion
- Bundled runtime validation for `Config` collection mutation, display-view
  management, runtime settings, `ConfigIOProxy`, `FileRules`, and
  `ViewingRules` safe wrapper behavior
- Bundled runtime validation for `Baker` output, `CDLTransform`,
  `FileTransform`, `ExponentTransform`, `GradingPrimaryTransform`,
  `GradingToneTransform`, `GradingRGBCurveTransform`,
  `GradingHueCurveTransform`, `FixedFunctionTransform`, `LogTransform`,
  `LogAffineTransform`, `LogCameraTransform`, `Lut1DTransform`,
  `Lut3DTransform`, `RangeTransform`, `ExposureContrastTransform`,
  `ViewTransform`, `DisplayViewTransform`, `Look`, and `LookTransform`
- Real bundled-package validation for `ocio-sys`, including offline packaged
  bundled builds that exercise `cargo build --features bundled --offline`
  from the extracted package directory
- Parity checker reporting `822/822` OCIO C++ header methods bridged with
  `1066` bridge.hpp functions, `1067` `lib.rs` declarations, and `1050`
  bridge-backed safe-wrapper matches
- Multi-platform stub CI coverage across Linux, macOS, and Windows for
  `--no-default-features` test and example execution
- Release and contribution documentation for build, packaging, and
  verification workflows

### Changed

- API surface now targets real OCIO 2.5 behavior: stubs have been replaced
  with bridge-backed implementations across the exposed wrapper layer
- Packaged `ocio-sys` crate vendors the upstream OpenColorIO source tree
  plus transitive dependency sources, enabling offline bundled builds from
  the published package
- README and release guidance now match the actual build gating logic for
  real OCIO mode (`OCIO_RS_ENABLE_REAL=1` or `--features bundled`)
- Project status and migration guidance describe `0.2.0` as a broadly
  usable early-adopter OCIO 2.5 line rather than a placeholder cleanup
  release
- Release-readiness guidance reflects a clean parity report and green
  fmt/clippy/stub/bundled/doc verification

### Fixed

- Packaged bundled builds no longer depend on cloning upstream OCIO
  dependency sources for the current supported bundled configuration

## [0.1.1] - 2026-05-20

### Added

- Initial published crate line targeting OpenColorIO 2.5.2
