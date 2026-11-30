# CPU wrapper benchmark

Compare the safe Rust API with a C ABI function that calls the same linked
OpenColorIO C++ library. Run from the repository root with matching OCIO 2.6
headers, including the generated `OpenColorIO/OpenColorABI.h`. On Windows,
use static linking. For example, to benchmark an installed 2.6 build:

```powershell
$env:OCIO_INSTALL_DIR = 'C:\path\to\ocio-install'
$env:OCIO_BENCH_INCLUDE_DIR = Join-Path $env:OCIO_INSTALL_DIR 'include'
cargo run --release --locked --manifest-path tools/cpu-benchmark/Cargo.toml
```

Leave `OCIO_INSTALL_DIR` unset to benchmark bundled OCIO instead; the include
directory must still match the linked version.

- **Pixels:** Applies a channel-swap matrix to 1, 16 and 1024 F32 RGBA pixels.
  The tool checks results, warms both paths, alternates their order and reports
  the median of seven rounds. Setup and allocation are outside the timed loop.
  The direct C++ path includes one FFI call per iteration.
- **Grading curves:** Compares retained and copied spline reads, single-call
  slope access, and individual versus bulk point reads into preallocated buffers.
  Incremental and checked bulk writes are timed separately; the latter also
  validates the complete snapshot.

Use a release build on a quiet machine. Compare like workloads: the timings
include the validation and number of FFI calls for the particular API measured.
