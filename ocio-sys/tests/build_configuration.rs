use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

static NEXT_TEMP_ID: AtomicUsize = AtomicUsize::new(0);
static CARGO_LOCK: Mutex<()> = Mutex::new(());

const FAKE_PKG_CONFIG_SOURCE: &str = r#"
use std::env;
use std::path::{Path, PathBuf};
use std::process;

fn normalized(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn version_tuple(value: &str) -> (u32, u32, u32) {
    let mut parts = value.split('.').map(|part| part.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn main() {
    if env::var_os("FAKE_PKG_CONFIG_FAIL").is_some() {
        eprintln!("fake pkg-config: requested probe failure");
        process::exit(1);
    }

    if let Some(expected) = env::var_os("FAKE_PKG_CONFIG_EXPECT_PATH") {
        let expected = PathBuf::from(expected);
        let actual = env::var_os("PKG_CONFIG_PATH").unwrap_or_default();
        if !env::split_paths(&actual).any(|path| path == expected) {
            eprintln!(
                "fake pkg-config: PKG_CONFIG_PATH does not contain {} (actual: {:?})",
                expected.display(),
                actual
            );
            process::exit(2);
        }
    }

    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.iter().any(|arg| arg == "--libs") {
        if let Some(expected) = env::var_os("FAKE_PKG_CONFIG_EXPECT_ARG") {
            let expected = expected.to_string_lossy();
            if !args.iter().any(|arg| arg == expected.as_ref()) {
                eprintln!(
                    "fake pkg-config: expected argument {expected:?} (actual: {args:?})"
                );
                process::exit(3);
            }
        }
    }
    let version = env::var("FAKE_PKG_CONFIG_VERSION").unwrap_or_else(|_| "2.5.2".into());
    let current = version_tuple(&version);
    for arg in &args {
        if let Some(required) = arg.strip_prefix("--atleast-version=") {
            if current < version_tuple(required) {
                process::exit(4);
            }
        }
        let requirement = arg.split_whitespace().collect::<Vec<_>>();
        if requirement.len() == 3 {
            if requirement[1] == ">=" && current < version_tuple(requirement[2]) {
                process::exit(4);
            }
            if requirement[1] == "<" && current >= version_tuple(requirement[2]) {
                process::exit(4);
            }
        }
    }
    for requirement in args.windows(3) {
        if requirement[1] == ">=" && current < version_tuple(&requirement[2]) {
            process::exit(4);
        }
        if requirement[1] == "<" && current >= version_tuple(&requirement[2]) {
            process::exit(4);
        }
    }
    if args.iter().any(|arg| arg == "--modversion") {
        println!("{version}");
        return;
    }

    let include = PathBuf::from(env::var_os("FAKE_PKG_CONFIG_INCLUDE").unwrap());
    let lib = PathBuf::from(env::var_os("FAKE_PKG_CONFIG_LIB").unwrap());
    println!(
        "-I{} -L{} -lOpenColorIO",
        normalized(&include),
        normalized(&lib)
    );
}
"#;

struct ProbeFixture {
    root: PathBuf,
    manifest: PathBuf,
    fake_pkg_config: PathBuf,
    install_dir: PathBuf,
    pkg_config_dir: PathBuf,
    include_dir: PathBuf,
    lib_dir: PathBuf,
}

impl ProbeFixture {
    fn new(enable_bundled: bool) -> Self {
        if enable_bundled {
            Self::with_features(&["bundled"])
        } else {
            Self::with_features(&[])
        }
    }

    fn with_features(features: &[&str]) -> Self {
        Self::with_features_in(features, &std::env::temp_dir())
    }

    fn with_features_in(features: &[&str], temp_root: &Path) -> Self {
        Self::with_dependency_in(Some(features), temp_root)
    }

    fn with_dependency_in(features: Option<&[&str]>, temp_root: &Path) -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let root = temp_root.join(format!(
            "ocio-sys-build-configuration-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("src")).unwrap();

        let ocio_sys_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let dependency = if let Some(features) = features {
            let features = features
                .iter()
                .map(|feature| format!("'{feature}'"))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "ocio-sys = {{ path = '{}', default-features = false, features = [{features}] }}",
                toml_path(&ocio_sys_dir)
            )
        } else {
            format!("ocio-sys = {{ path = '{}' }}", toml_path(&ocio_sys_dir))
        };
        fs::write(
            root.join("Cargo.toml"),
            format!(
                "[package]\nname = 'ocio-sys-build-probe'\nversion = '0.0.0'\nedition = '2021'\n\n[workspace]\n\n[dependencies]\n{dependency}\n"
            ),
        )
        .unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn probe() {}\n").unwrap();

        let install_dir = root.join("installed-ocio");
        let pkg_config_dir = install_dir.join("lib").join("pkgconfig");
        let include_dir = install_dir.join("include");
        let lib_dir = install_dir.join("lib");
        fs::create_dir_all(&pkg_config_dir).unwrap();
        fs::create_dir_all(&lib_dir).unwrap();
        fs::write(pkg_config_dir.join("OpenColorIO.pc"), []).unwrap();
        prepare_headers(&ocio_sys_dir, &include_dir);
        fs::write(
            lib_dir.join(if cfg!(target_os = "windows") {
                "OpenColorIO.lib"
            } else {
                "libOpenColorIO.a"
            }),
            [],
        )
        .unwrap();

        let fake_source = root.join("fake-pkg-config.rs");
        fs::write(&fake_source, FAKE_PKG_CONFIG_SOURCE).unwrap();
        let fake_pkg_config = root.join(format!("fake-pkg-config{}", std::env::consts::EXE_SUFFIX));
        let output = Command::new("rustc")
            .arg(&fake_source)
            .arg("-o")
            .arg(&fake_pkg_config)
            .output()
            .expect("rustc should compile the fake pkg-config boundary");
        assert!(
            output.status.success(),
            "failed to compile fake pkg-config:\n{}",
            output_text(&output)
        );

        Self {
            manifest: root.join("Cargo.toml"),
            root,
            fake_pkg_config,
            install_dir,
            pkg_config_dir,
            include_dir,
            lib_dir,
        }
    }

    fn cargo_check(&self, configure: impl FnOnce(&mut Command)) -> Output {
        let _guard = CARGO_LOCK.lock().unwrap();
        let ocio_sys_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let target_dir = ocio_sys_dir
            .parent()
            .unwrap()
            .join("target")
            .join("build-configuration-tests");
        let mut command = Command::new(env!("CARGO"));
        command
            .arg("check")
            .arg("--offline")
            .arg("--color=never")
            .arg("-vv")
            .arg("--manifest-path")
            .arg(&self.manifest)
            .env("CARGO_TARGET_DIR", target_dir)
            .env("PKG_CONFIG", &self.fake_pkg_config)
            .env("FAKE_PKG_CONFIG_INCLUDE", &self.include_dir)
            .env("FAKE_PKG_CONFIG_LIB", &self.lib_dir)
            .env("FAKE_PKG_CONFIG_VERSION", "2.5.2")
            .env_remove("PKG_CONFIG_PATH")
            .env_remove("FAKE_PKG_CONFIG_EXPECT_ARG")
            .env_remove("SYSTEM_DEPS_BUILD_INTERNAL")
            .env_remove("SYSTEM_DEPS_OPENCOLORIO_BUILD_INTERNAL")
            .env_remove("SYSTEM_DEPS_OPENCOLORIO_INCLUDE")
            .env_remove("SYSTEM_DEPS_OPENCOLORIO_LIB")
            .env_remove("SYSTEM_DEPS_OPENCOLORIO_LINK")
            .env_remove("SYSTEM_DEPS_OPENCOLORIO_NO_PKG_CONFIG")
            .env_remove("SYSTEM_DEPS_OPENCOLORIO_SEARCH_NATIVE")
            .env_remove("OCIO_INSTALL_DIR")
            .env_remove("OCIO_SOURCE_DIR")
            .env_remove("OCIO_RS_ENABLE_REAL")
            .env_remove("OCIO_RS_LINK");
        configure(&mut command);
        command.output().expect("nested cargo check should run")
    }
}

impl Drop for ProbeFixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn nested_probe_is_an_independent_workspace() {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let temp_root = workspace.parent().unwrap().join("target");
    let fixture = ProbeFixture::with_features_in(&[], &temp_root);
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .arg("--manifest-path")
        .arg(&fixture.manifest)
        .output()
        .expect("nested cargo metadata should run");
    assert!(output.status.success(), "{}", output_text(&output));
}

#[test]
fn installed_prefix_is_added_to_pkg_config_search_path() {
    let fixture = ProbeFixture::new(false);
    let output = fixture.cargo_check(|command| {
        command
            .env("OCIO_RS_ENABLE_REAL", "1")
            .env("OCIO_INSTALL_DIR", &fixture.install_dir)
            .env("FAKE_PKG_CONFIG_EXPECT_PATH", &fixture.pkg_config_dir)
            .env("FAKE_PKG_CONFIG_EXPECT_ARG", "opencolorio < 2.7");
    });

    assert!(
        output.status.success(),
        "OCIO_INSTALL_DIR should make its pkg-config metadata discoverable:\n{}",
        output_text(&output)
    );
}

#[cfg(feature = "bundled")]
#[test]
fn installed_prefix_takes_precedence_over_the_bundled_default() {
    let fixture = ProbeFixture::new(true);
    let invalid_source = fixture.root.join("invalid-ocio-source");
    fs::create_dir_all(&invalid_source).unwrap();
    fs::write(
        invalid_source.join("CMakeLists.txt"),
        "this is deliberately not valid CMake\n",
    )
    .unwrap();
    let output = fixture.cargo_check(|command| {
        command
            .env("OCIO_INSTALL_DIR", &fixture.install_dir)
            .env("OCIO_SOURCE_DIR", &invalid_source)
            .env("FAKE_PKG_CONFIG_EXPECT_PATH", &fixture.pkg_config_dir);
    });

    assert!(
        output.status.success(),
        "an explicit OCIO_INSTALL_DIR should be used before the bundled fallback:\n{}",
        output_text(&output)
    );
}

#[test]
fn explicit_prefix_rejects_forced_source_build() {
    let fixture = ProbeFixture::with_features(&["auto"]);
    let output = fixture.cargo_check(|command| {
        command
            .env("OCIO_INSTALL_DIR", &fixture.install_dir)
            .env("SYSTEM_DEPS_OPENCOLORIO_BUILD_INTERNAL", "always");
    });
    assert!(!output.status.success());
    let text = output_text(&output);
    assert!(
        text.contains("OCIO_INSTALL_DIR conflicts with forcing"),
        "{text}"
    );
}

#[test]
fn missing_explicit_source_does_not_fall_back_to_vendor() {
    let fixture = ProbeFixture::with_features(&["auto"]);
    let output = fixture.cargo_check(|command| {
        command
            .env("FAKE_PKG_CONFIG_FAIL", "1")
            .env("OCIO_SOURCE_DIR", fixture.root.join("missing-ocio-source"));
    });
    assert!(!output.status.success());
    let text = output_text(&output);
    assert!(
        text.contains("has no CMakeLists.txt") && text.contains("missing-ocio-source"),
        "{text}"
    );
}

#[test]
fn installed_prefix_without_pkg_config_uses_the_legacy_layout() {
    let fixture = ProbeFixture::new(false);
    fs::remove_file(fixture.pkg_config_dir.join("OpenColorIO.pc")).unwrap();
    let output = fixture.cargo_check(|command| {
        command
            .env("OCIO_RS_ENABLE_REAL", "1")
            .env("OCIO_INSTALL_DIR", &fixture.install_dir)
            .env("FAKE_PKG_CONFIG_FAIL", "1");
    });
    let text = output_text(&output);

    assert!(
        output.status.success(),
        "OCIO_INSTALL_DIR should keep supporting include/ and lib/ without pkg-config:\n{text}"
    );
    assert!(
        text.contains(&format!(
            "rustc-link-search=native={}",
            fixture.lib_dir.display()
        )),
        "the legacy installation's library directory should be linked:\n{text}"
    );
}

#[test]
fn auto_mode_reaches_the_registered_fallback_when_pkg_config_misses() {
    let fixture = ProbeFixture::new(false);
    let output = fixture.cargo_check(|command| {
        command
            .env("OCIO_RS_ENABLE_REAL", "1")
            .env("SYSTEM_DEPS_OPENCOLORIO_BUILD_INTERNAL", "auto")
            .env("FAKE_PKG_CONFIG_FAIL", "1");
    });
    let text = output_text(&output);

    assert!(
        !output.status.success(),
        "the unavailable internal build should stop the fallback"
    );
    assert!(
        text.contains("requires enabling ocio-sys' `auto` or `bundled` feature"),
        "auto mode should reach the registered fallback without requiring bundled dependencies:\n{text}"
    );
    assert!(
        !text.contains("BuildInternalNoClosure"),
        "auto mode must not lose the fallback closure through a name mismatch:\n{text}"
    );
}

#[test]
fn default_reaches_the_bundled_build_when_pkg_config_misses() {
    let fixture = ProbeFixture::with_dependency_in(None, &std::env::temp_dir());
    let invalid_source = fixture.root.join("invalid-ocio-source");
    fs::create_dir_all(&invalid_source).unwrap();
    fs::write(
        invalid_source.join("CMakeLists.txt"),
        "this is deliberately not valid CMake\n",
    )
    .unwrap();
    let output = fixture.cargo_check(|command| {
        command
            .env("FAKE_PKG_CONFIG_FAIL", "1")
            .env("OCIO_SOURCE_DIR", &invalid_source);
    });
    let text = output_text(&output);

    assert!(
        !output.status.success(),
        "the deliberately missing source tree should stop the fallback"
    );
    assert!(
        text.contains("does not declare project(OpenColorIO)"),
        "auto mode should reach the registered bundled fallback:\n{text}"
    );
    assert!(
        !text.contains("BuildInternalNoClosure"),
        "auto mode must not lose the fallback closure through a name mismatch:\n{text}"
    );
}

#[test]
fn stub_and_auto_cannot_be_unified_silently() {
    let fixture = ProbeFixture::with_features(&["auto", "stub"]);
    let output = fixture.cargo_check(|_| {});
    assert!(!output.status.success());
    assert!(output_text(&output).contains("the 'stub' feature conflicts with real backends"));
}

#[test]
fn system_feature_stays_strict_with_auto_enabled() {
    let fixture = ProbeFixture::with_features(&["auto", "system"]);
    let invalid_source = fixture.root.join("invalid-ocio-source");
    fs::create_dir_all(&invalid_source).unwrap();
    let output = fixture.cargo_check(|command| {
        command
            .env("FAKE_PKG_CONFIG_FAIL", "1")
            .env("SYSTEM_DEPS_OPENCOLORIO_BUILD_INTERNAL", "always")
            .env("OCIO_SOURCE_DIR", &invalid_source);
    });
    let text = output_text(&output);
    assert!(
        !output.status.success(),
        "missing system OCIO must fail: {text}"
    );
    assert!(text.contains("the 'system' feature is enabled"), "{text}");
    assert!(
        !text.contains("does not declare project(OpenColorIO)"),
        "{text}"
    );
}

#[test]
fn static_system_install_detects_transitive_dependency_names() {
    let fixture = ProbeFixture::new(false);
    for file_name in if cfg!(target_os = "windows") {
        ["Imath-3_1.lib", "minizip.lib"]
    } else {
        ["libImath-3_1.a", "libminizip.a"]
    } {
        fs::write(fixture.lib_dir.join(file_name), []).unwrap();
    }
    let output = fixture.cargo_check(|command| {
        command
            .env("OCIO_RS_ENABLE_REAL", "1")
            .env("OCIO_RS_LINK", "static");
    });
    let text = output_text(&output);

    assert!(
        output.status.success(),
        "the fake system OpenColorIO install should be probeable:\n{text}"
    );

    let expected = if cfg!(target_os = "windows") {
        [
            "libexpatMD",
            "yaml-cpp",
            "Imath-3_1",
            "pystring",
            "minizip",
            "zlibstatic",
        ]
    } else {
        ["expat", "yaml-cpp", "Imath-3_1", "pystring", "minizip", "z"]
    };
    for library in expected {
        let directive = format!("rustc-link-lib=static={library}");
        assert!(
            text.lines().any(|line| line.ends_with(&directive)),
            "static system OpenColorIO should link {library} explicitly:\n{text}"
        );
    }

    if cfg!(target_os = "macos") {
        for framework in ["ColorSync", "CoreFoundation", "CoreGraphics", "IOKit"] {
            let directive = format!("rustc-link-lib=framework={framework}");
            assert!(
                text.lines().any(|line| line.ends_with(&directive)),
                "static system OpenColorIO should link {framework} explicitly:\n{text}"
            );
        }
    }
}

#[test]
fn shared_only_system_install_skips_transitive_static_deps() {
    let fixture = ProbeFixture::new(false);
    // Homebrew and most distributions ship OpenColorIO as a shared library only.
    // `OCIO_RS_LINK` still defaults to static, but the probe can only satisfy it
    // dynamically, so the private dependencies must not be requested as archives.
    fs::remove_file(fixture.lib_dir.join(if cfg!(target_os = "windows") {
        "OpenColorIO.lib"
    } else {
        "libOpenColorIO.a"
    }))
    .unwrap();
    fs::write(
        fixture.lib_dir.join(if cfg!(target_os = "windows") {
            "OpenColorIO.dll"
        } else if cfg!(target_os = "macos") {
            "libOpenColorIO.dylib"
        } else {
            "libOpenColorIO.so"
        }),
        [],
    )
    .unwrap();

    let output = fixture.cargo_check(|command| {
        command
            .env("OCIO_RS_ENABLE_REAL", "1")
            .env("OCIO_RS_LINK", "static");
    });
    let text = output_text(&output);

    assert!(
        output.status.success(),
        "a shared-only system OpenColorIO should still be probeable:\n{text}"
    );

    for library in ["expat", "yaml-cpp", "pystring"] {
        let directive = format!("rustc-link-lib=static={library}");
        assert!(
            !text.lines().any(|line| line.ends_with(&directive)),
            "a shared-only system OpenColorIO must not request {library} as a static archive:\n{text}"
        );
    }
}

fn prepare_headers(ocio_sys_dir: &Path, include_dir: &Path) {
    let source = ocio_sys_dir
        .join("tests")
        .join("fixtures")
        .join("ocio-2.5.2")
        .join("OpenColorIO");
    let destination = include_dir.join("OpenColorIO");
    fs::create_dir_all(&destination).unwrap();
    for file in [
        "OpenColorAppHelpers.h",
        "OpenColorIO.h",
        "OpenColorTransforms.h",
        "OpenColorTypes.h",
    ] {
        fs::copy(source.join(file), destination.join(file)).unwrap();
    }

    let abi = fs::read_to_string(source.join("OpenColorABI.h.in"))
        .unwrap()
        .replace("@OCIO_NAMESPACE@", "OpenColorIO_v2_5")
        .replace("@OpenColorIO_VERSION@", "2.5.2")
        .replace("@OpenColorIO_VERSION_RELEASE_TYPE@", "")
        .replace("@OpenColorIO_VERSION_MAJOR@", "2")
        .replace("@OpenColorIO_VERSION_MINOR@", "5")
        .replace("@OpenColorIO_VERSION_PATCH@", "2");
    fs::write(destination.join("OpenColorABI.h"), abi).unwrap();
}

fn toml_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "''")
}

fn output_text(output: &Output) -> String {
    format!(
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn default_backend_accepts_a_compatible_ambient_opencolorio() {
    let fixture = ProbeFixture::with_dependency_in(None, &std::env::temp_dir());
    let output = fixture.cargo_check(|_| {});
    let text = output_text(&output);

    assert!(
        output.status.success(),
        "the auto backend should find the installed library:\n{text}"
    );
    assert!(
        !text.contains("rustc-cfg=ocio_stub"),
        "the auto backend must not silently select a stub:\n{text}"
    );
}

#[test]
fn explicit_stub_build_is_available_without_opencolorio() {
    let fixture = ProbeFixture::with_features(&["stub"]);
    let output = fixture.cargo_check(|command| {
        command.env("FAKE_PKG_CONFIG_FAIL", "1");
    });
    let text = output_text(&output);

    assert!(
        output.status.success(),
        "the explicit stub should build without OpenColorIO:\n{text}"
    );
    assert!(
        text.contains("rustc-cfg=ocio_stub"),
        "the explicit stub should advertise itself through the ocio_stub cfg:\n{text}"
    );
    assert!(
        text.contains("building ocio-sys in explicit stub mode"),
        "the default should report the selected backend:\n{text}"
    );
}

#[test]
fn enable_real_turns_a_failed_probe_into_an_error() {
    let fixture = ProbeFixture::new(false);
    let output = fixture.cargo_check(|command| {
        command
            .env("OCIO_RS_ENABLE_REAL", "1")
            .env("FAKE_PKG_CONFIG_FAIL", "1");
    });
    let text = output_text(&output);

    assert!(
        !output.status.success(),
        "OCIO_RS_ENABLE_REAL should refuse to silently produce a stub:\n{text}"
    );
    assert!(
        text.contains("OCIO_RS_ENABLE_REAL is set"),
        "the failure should name what made a real OpenColorIO mandatory:\n{text}"
    );
}

#[test]
fn enable_real_set_to_a_false_value_forces_the_stub() {
    let fixture = ProbeFixture::new(false);
    let output = fixture.cargo_check(|command| {
        command.env("OCIO_RS_ENABLE_REAL", "0");
    });
    let text = output_text(&output);

    assert!(
        output.status.success(),
        "OCIO_RS_ENABLE_REAL=0 should build:\n{text}"
    );
    assert!(
        text.contains("rustc-cfg=ocio_stub"),
        "OCIO_RS_ENABLE_REAL=0 should force the stub even where OpenColorIO is installed:\n{text}"
    );
}

#[test]
fn system_feature_requires_and_links_installed_opencolorio() {
    let fixture = ProbeFixture::with_features(&["system"]);
    let output = fixture.cargo_check(|_| {});
    let text = output_text(&output);

    assert!(
        output.status.success(),
        "the system feature should use a compatible installed OpenColorIO:\n{text}"
    );
    assert!(
        !text.contains("rustc-cfg=ocio_stub"),
        "the system feature must never fall back to the stub:\n{text}"
    );
}

#[test]
fn invalid_enable_real_value_is_rejected() {
    let fixture = ProbeFixture::new(false);
    let output = fixture.cargo_check(|command| {
        command.env("OCIO_RS_ENABLE_REAL", "tru");
    });
    let text = output_text(&output);

    assert!(!output.status.success(), "invalid backend intent must fail");
    assert!(
        text.contains("OCIO_RS_ENABLE_REAL must be one of"),
        "the failure should identify the invalid setting:\n{text}"
    );
}

#[test]
fn system_baseline_enforces_supported_version_range() {
    for (version, should_succeed) in [
        ("2.4.0", false),
        ("2.4.1", true),
        ("2.5.2", true),
        ("2.6.0", true),
        ("2.7.0", false),
    ] {
        let fixture = ProbeFixture::with_features(&["system"]);
        let output = fixture.cargo_check(|command| {
            command.env("FAKE_PKG_CONFIG_VERSION", version);
        });
        assert_eq!(
            output.status.success(),
            should_succeed,
            "unexpected baseline result for OpenColorIO {version}:\n{}",
            output_text(&output)
        );
    }
}

#[test]
fn system_v2_5_enforces_supported_version_range() {
    for (version, should_succeed) in [
        ("2.5.0", false),
        ("2.5.1", true),
        ("2.5.2", true),
        ("2.6.0", true),
        ("2.7.0", false),
    ] {
        let fixture = ProbeFixture::with_features(&["system", "v2_5"]);
        let output = fixture.cargo_check(|command| {
            command.env("FAKE_PKG_CONFIG_VERSION", version);
        });
        assert_eq!(
            output.status.success(),
            should_succeed,
            "unexpected v2_5 result for OpenColorIO {version}:\n{}",
            output_text(&output)
        );
    }
}

#[test]
fn system_v2_6_rejects_incompatible_metadata_or_headers() {
    // The fixture always supplies genuine 2.5.2 headers. Even if pkg-config
    // advertises 2.6.0, the compiler must reject the mismatched installation.
    for version in ["2.5.2", "2.6.0", "2.7.0"] {
        let fixture = ProbeFixture::with_features(&["system", "v2_6"]);
        let output = fixture.cargo_check(|command| {
            command.env("FAKE_PKG_CONFIG_VERSION", version);
        });
        let text = output_text(&output);
        assert!(
            !output.status.success(),
            "unexpected v2_6 result for OpenColorIO {version}:\n{}",
            text
        );
        if version == "2.6.0" {
            assert!(
                text.contains("feature v2_6 requires OpenColorIO 2.6.0 or newer"),
                "{text}"
            );
        }
    }
}
