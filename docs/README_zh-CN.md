# ocio-rs

[![CI](https://github.com/shaloong/ocio-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/shaloong/ocio-rs/actions)
[![crates.io](https://img.shields.io/crates/v/ocio-rs)](https://crates.io/crates/ocio-rs)
[![docs.rs](https://img.shields.io/docsrs/ocio-rs)](https://docs.rs/ocio-rs)
[![license](https://img.shields.io/crates/l/ocio-rs)](../LICENSE)

[OpenColorIO](https://opencolorio.org/) 的 Rust 绑定。用它加载色彩配置、创建处理器，在 CPU 上处理像素，或为渲染器提取着色器代码和纹理。

[English](../README.md) · [API 文档](https://docs.rs/ocio-rs) · [从旧版升级到 0.5](MIGRATION_zh-CN.md#050)

## 快速开始

```toml
[dependencies]
ocio-rs = "0.5"
```

下面的颜色空间名称或角色需要在你的配置中定义：

```rust
use ocio_rs::{Config, Result};

fn convert(config: &Config, rgba: &mut [f32; 4]) -> Result<()> {
    let processor = config.processor("scene_linear", "srgb_texture")?;
    processor.default_cpu_processor()?.try_apply_rgba(rgba)
}
```

用 `Config::from_file(path)` 加载配置。处理整幅图像或连续多帧时，建议复用 CPU 处理器，按批传入像素。在仓库根目录运行 `cargo run --example native_smoke` 可以试用一个矩阵变换，无需配置文件。

## 构建

默认模式（`auto`）优先使用能找到的系统 OpenColorIO，兼容范围为 `>= 2.4.1, < 2.7`；找不到兼容版本时，编译随包提供的 2.6.0。编译桥接代码需要支持 C++17 的编译器；编译随包源码还需要 CMake 3.17 或更高版本。

| 使用场景 | Cargo feature |
| --- | --- |
| 系统有兼容库就使用，否则从源码构建 | 默认 |
| 必须使用已安装的 OCIO，如发行版打包或宿主插件 | `system` |
| 编译随包提供的 OCIO | `bundled` |
| 仅测试接口，不执行颜色处理 | 关闭默认 feature，启用 `stub` |

构建时通过 `pkg-config` 查找系统库。要指定安装位置，可将 `OCIO_INSTALL_DIR` 设为安装前缀；即使启用了 `bundled`，此设置也会选择已安装的库。动态链接时设置 `OCIO_RS_LINK=dynamic`，并确保运行时能找到动态库。在 Windows 上，将安装目录下的 `bin` 和依赖 DLL 所在目录加入 `PATH`。自定义源码位置及 feature 优先级见[构建参考](DEVELOPMENT.md#build-configuration)。

## 选择 API 版本

默认 Rust 接口以 OCIO 2.4.1 为基线。使用较新版本的接口时，请启用对应的 feature：

| Feature | 最低 OCIO 版本 | 接口示例 |
| --- | --- | --- |
| `v2_5` | 2.5.1 | 色相曲线、GPU uniform 缓冲区、着色器绑定索引 |
| `v2_6`（包含 `v2_5`） | 2.6.0 | 显示设备与视图别名、HDR 兼容性、ACES RGB↔HMJ |

例如，在默认后端启用 `features = ["v2_6"]`，会优先使用已安装的 2.6.x，否则编译随包的 2.6.0。若启用 `["system", "v2_6"]`，则必须安装 2.6.x。

使用外部 OCIO 提取 GPU 着色器时，请参阅[多行 LUT 的兼容性说明](../STATUS.md#gpu-lut-compatibility)。

## 相关文档

[迁移指南](MIGRATION_zh-CN.md) · [更新日志](../CHANGELOG.md) · [已测试平台](../STATUS.md) · [贡献指南](../CONTRIBUTING.md)

[BSD-3-Clause](../LICENSE)。OpenColorIO 是 Academy Software Foundation 的商标，本项目与该基金会无隶属关系。
