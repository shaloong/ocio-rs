# ocio-rs

[![CI](https://github.com/shaloong/ocio-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/shaloong/ocio-rs/actions)
[![crates.io](https://img.shields.io/crates/v/ocio-rs)](https://crates.io/crates/ocio-rs)
[![docs.rs](https://img.shields.io/docsrs/ocio-rs)](https://docs.rs/ocio-rs)
[![license](https://img.shields.io/crates/l/ocio-rs)](../LICENSE)

[OpenColorIO](https://opencolorio.org/) 的 Rust 绑定。

0.5 默认优先使用兼容的系统 OpenColorIO（`>= 2.4.1, < 2.7`），找不到就构建随包
提供的 2.6.0。默认 Rust 接口覆盖整个兼容范围；使用 2.6 新接口时启用 `v2_6`。

> [English](../README.md)

> 破坏性 API 变更见 [MIGRATION_zh-CN.md](MIGRATION_zh-CN.md)。

目前 bundled 验证已经不只是链接或 smoke test，下面这些高频运行时路径也有了
真实行为覆盖：

- `Config` 的 multi-config/display-view 行为，以及 virtual/shared view 元数据
- `FileRules` 的插入、regex/custom key 往返和挂载到 `Config`
- `DynamicProperty` 在 `Processor`、`CPUProcessor` 与提取后的 GPU descriptor
  之间的运行时语义
- `GpuShaderDesc` 的提取结构、资源元数据、配置往返，以及手工 shader 片段 /
  texture / uniform 插入
- `CPUProcessor` 的 packed/pixels 执行路径，包括 `RGB(A)` buffer 的 stride 保持行为

普通应用只需依赖 `ocio-rs = "0.5"`。必须链接已安装的 OpenColorIO 时：

```toml
[dependencies]
ocio-rs = { version = "0.5", features = ["system"] }
```

此配置使用系统安装的 OpenColorIO，适合发行版打包和 GStreamer 等插件。
构建时设置 `OCIO_RS_LINK=dynamic` 可明确选择动态链接；同时需要安装 OCIO
开发包和 `pkg-config`。源码构建用 `features = ["bundled"]`；按需启用
`v2_5`（要求 2.5.1+）或 `v2_6`（要求 2.6.x）。从旧版本升级请阅读
[0.5 迁移说明](MIGRATION_zh-CN.md#050)。

## 构建

默认先探测兼容的系统 OCIO，未找到时构建 bundled 2.6.0。
源码构建需要 C++17 工具链及 CMake 3.17 或更新版本。真实后端失败会终止构建。
**Stub 模式**需显式选择 `--no-default-features --features stub`：API 返回占位默认值，不执行颜色
管理，仅用于接口验证。依赖真实 OCIO 的测试会报告 ignored，不能把 stub 绿灯
当作真实颜色处理已通过验证。

```bash
cargo build --no-default-features --features stub
cargo test --no-default-features --features stub
```

**真实 OCIO 模式**：

```bash
# 编译 vendored OCIO 源码，静态链接
git clone --recursive https://github.com/shaloong/ocio-rs
cd ocio-rs
cargo build --features bundled

# 将 bundled OCIO 编译为动态库
OCIO_RS_LINK=dynamic cargo build --features bundled

# 使用 pkg-config 可发现的预装 OCIO
cargo build --features system

# 使用自定义安装前缀中的预装 OCIO
OCIO_INSTALL_DIR=/path/to/ocio cargo build --features system

# 使用预装的 OCIO 动态库，而不是静态库
OCIO_INSTALL_DIR=/path/to/ocio OCIO_RS_LINK=dynamic cargo build --features system
```

`OCIO_SOURCE_DIR` 仅在源码构建时使用；要强制使用该源码而不是优先使用兼容的
系统库，请启用 `bundled` 且不设置 `OCIO_INSTALL_DIR`。显式指定无效源码目录
会报错，不会偷偷使用 vendored 源码。安装前缀与强制源码构建不可同时指定。

预装模式接受 OpenColorIO `>= 2.4.1, < 2.7`；启用 `v2_5` 时要求
`>= 2.5.1, < 2.7`；`v2_6` 要求 `>= 2.6.0, < 2.7`。系统依次通过 pkg-config 探测
`opencolorio` / `OpenColorIO`。`OCIO_INSTALL_DIR` 会把安装前缀下的
`lib/pkgconfig`、`lib64/pkgconfig` 和 `share/pkgconfig` 加入搜索路径；对于没有
`.pc` 文件的旧安装，传统的 `include`、`lib`、`lib64` 布局仍然可用。也可以直接
设置 `PKG_CONFIG_PATH`。

后端 feature 遵循 Cargo 的加法语义：默认 `auto` 优先探测系统库，否则构建 bundled；
关闭默认 feature 后须显式选择 `stub` 才会启用测试替身，否则要求系统库。
`system` 要求系统安装；`bundled` 增加源码构建 Adapter，并在 Cargo 同时合并
`system` 时优先。`OCIO_RS_ENABLE_REAL=0/1` 作为旧调用方式保留；显式设置
`OCIO_INSTALL_DIR` 也会请求真实后端。无效值和与 feature 冲突的配置会报错。

`bundled` feature 默认构建 vendored 源码，以保持历史行为。设置
`SYSTEM_DEPS_OPENCOLORIO_BUILD_INTERNAL=auto` 后，会优先使用兼容的系统安装，
探测失败时再回退到 bundled 源码。
系统安装的发现需要 `pkg-config` 可执行文件。bundled 源码构建会直接描述它已知的
安装前缀，因此包括 Windows 在内都不再额外依赖 pkg-config。

`OCIO_RS_LINK` 默认是 `static`，以保持兼容性。如果 `OCIO_INSTALL_DIR` 指向的
OpenColorIO 安装提供动态库，可以设置为 `dynamic`（也接受 `shared` 和 `dylib`）。
运行程序时仍需确保系统 loader 能找到 OCIO 动态库，例如通过 `LD_LIBRARY_PATH`、
`DYLD_LIBRARY_PATH`、`PATH`，或包管理器提供的运行时配置。Windows 构建不再
复制 DLL 到 Cargo 的共享输出目录，请将安装的 `bin` 和依赖 DLL 路径加入 `PATH`。

`ocio-sys` 包含当前 bundled 构建配置所需的上游 OpenColorIO 源码树
以及传递依赖源码。打包后的 `ocio-sys` crate 会在发布审计中通过
`cargo build --features bundled --offline` 验证；执行前须先填充 Cargo 的 Rust
依赖缓存。

## 架构

不依赖外部 config 文件的真实处理验证：

```bash
OCIO_RS_LINK=dynamic cargo run --example native_smoke --features system
```

该示例在 stub 模式下会明确报错，并检查实际矩阵变换的像素结果。

## 目录结构

```text
ocio-rs/
├── ocio-sys/          C ABI 桥接、Rust FFI 声明与原生构建
├── src/               安全 Rust 封装
├── tools/generator/   从头文件生成供审查的初稿
├── tests/             集成测试
└── benches/           性能基准
```

颜色算法仍由 OpenColorIO 的 C++ 实现执行。C ABI 桥接类型、所有权和异常；安全
Rust 层负责生命周期、错误和缓冲区校验，常规 CPU 缓冲区直接传给原生层，不复制。
GPU 提取返回 shader 和资源数据，应用负责 GPU 编译、上传与执行。单次同步 Rust
hooks 是可选路径，不影响普通 descriptor 提取。

## 兼容性

支持范围为 `>= 2.4.1, < 2.7`；`v2_5` 将最低版本提高到 2.5.1。OCIO 2.7
及以后的版本需要单独验证，目前不在支持范围内。接口 feature 不决定后端选择。
原生 2.5.0 可使用基础接口，但纹理插入不会报告 shader binding 索引：该版本返回的是
按纹理类型分别计数的索引，binding 查询虚方法在 2.5.1 才加入。需要 binding 接口时，
请使用 2.5.1 或更新版本并启用 `v2_5`。

| feature | OCIO 接口级别 |
| ------- | ------------- |
| （无）  | 2.4.1         |
| `v2_5`  | 2.5.1         |
| `v2_6`  | 2.6.0         |

`v2_6` 包含 `v2_5`，开放显示和视图别名、色彩互操作 ID 查询、HDR 兼容检查、
HMJ 变换与 CLF ID 元数据。默认接口不因链接的库版本改变；`auto,v2_6` 会探测
系统 2.6.x，找不到才构建 bundled 2.6.0。显式 `system` 不回退。
该源码包含上游多行 GPU LUT 打包问题的修复；已安装库和
外部源码不自动包含此修复。对尚未修复的外部库，如果 LUT 长度未知，可使用
`GPUProcessor::try_extract_shader_info_checked`，或在自定义提取前调用
`validate_shader_texture_layout`。检查会生成两次 shader 资源，可能保守地拒绝非
LUT 纹理，并要求探测和提取之间资源生成状态不变。普通提取保留原生行为。

| ocio-rs | OCIO   |
| ------- | ------ |
| 0.5.0   | v2.6.0 |
| 0.4.0   | v2.5.2 |
| 0.3.0   | v2.5.2 |
| 0.2.1   | v2.5.2 |
| 0.2.0   | v2.5.2 |
| 0.1.1   | v2.5.2 |
| 0.1.0   | v2.5.1 |

依赖版本和升级验证流程见[开发指南](DEVELOPMENT.md)。

`main` 是默认分支和发布线；日常开发 PR 投向 `develop`，再由 `develop`
晋级到 `main`。具体检查和分支规则见 [CONTRIBUTING.md](../CONTRIBUTING.md)。

在生产依赖某个 API 区域之前，请先查看 [STATUS.md](../STATUS.md) 了解当前验证
范围与发布注意事项。

## 许可

[BSD-3-Clause](../LICENSE)。

OpenColorIO 是 Academy Software Foundation 的商标。本项目与 ASWF 无关。
