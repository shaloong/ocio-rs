# 迁移指南

[English](MIGRATION.md) · [更新日志](../CHANGELOG.md)

## 0.5.0

将 `ocio-rs` 的依赖版本改为 `"0.5"`。如果直接使用 `ocio-sys`，也将它升到同一版本。

### 后端与版本选择

默认构建从测试用的 stub 改为执行原生颜色处理。普通应用可移除 `OCIO_RS_ENABLE_REAL=1`，保留默认 feature。构建时会优先使用兼容的系统 OCIO（2.4.1 至 2.6.x），否则编译随包提供的 2.6.0。编译随包源码需要 C++17 和 CMake 3.17 或更高版本。

- **发行版或插件：** 如果必须使用已安装的库，保留 `system`。关闭默认 feature 且未选择后端时，也需要已安装的库。
- **使用新接口：** 按需启用 `v2_5`（最低 OCIO 2.5.1）或 `v2_6`（最低 2.6.0），仍可使用默认的自动选择。
- **自定义源码：** 启用 `bundled`、设置 `OCIO_SOURCE_DIR`，并取消设置 `OCIO_INSTALL_DIR`。指定的源码目录不存在时，构建会报错。
- **只测试接口：** 旧脚本中的 `--no-default-features` 或 `OCIO_RS_ENABLE_REAL=0` 改用 `--no-default-features --features stub`。请分开运行 stub 测试和原生测试；`--all-features` 会同时启用互斥的后端。

### Windows 动态库查找

构建过程不再向 Cargo 输出目录复制 DLL。使用 `OCIO_RS_LINK=dynamic` 时，请在启动测试或应用前，把 OCIO 安装目录下的 `bin` 和依赖 DLL 所在目录加入 `PATH`。

### GPU 着色器创建策略

移除了 `PersistentPolicyCreator`、`ShaderCacheIdPolicy`、`ShaderClonePolicy`、`ShaderTextureControl` 及其专用的 C ABI 函数。普通着色器提取和同步回调的用法不变。

| 原来的用途 | 0.5 的做法 |
| --- | --- |
| 多次提取共用 Rust 状态 | 由应用持有状态，每次调用 `try_extract_with_hooks` 时传入。 |
| 决定纹理存储方式或绑定位置 | 向 `try_extract_with_texture_control` 传入闭包；单次提取仍可使用 `ShaderTexturePolicy`。 |
| 提前指定缓存 ID | 通过本次提取的 `ShaderCreatorOptions` 传入。 |
| 保留原生创建器实例，或重写虚方法 `getCacheID()`、`clone()` | 用 `GpuShaderCreator::from_native_shared_ptr` 接入 C++ 创建器，再调用 `GPUProcessor::try_extract_to_creator`。C++ ABI 必须与链接的 OCIO 匹配。 |

### 底层 C 字符类型

直接调用 `ocio-sys` 或实现回调时，把显式标为 `i8` 的 C `char` 改为 `std::ffi::c_char`。这也适用于 C `char` 为无符号类型的平台，如 Linux ARM64。字节缓冲区仍用 `u8`。

## 0.4.0

### 合并参数快照和 GPU 原始指针

`ConfigMergingParameters` 的 `search_path`、`active_displays`、`active_views`、
`inactive_color_spaces`、`environment_var` 和 `environment_var_value` 现在返回
拥有所有权的 `CString`，需要借用时使用 `.as_c_str()`。这避免共享的原生参数被
修改后借用指针失效；原生共享修改语义不变。

四个旧版 `ocio-sys` GPU 纹理查询的名称和值输出类型修正为指针的指针。直接调用者
应分别传入 `&mut *const c_char` 或 `&mut *const f32`；返回指针仍借用 descriptor
的存储。高层纹理接口不受影响。

### 线程与全局配置

`Processor`、`CPUProcessor`、`GPUProcessor` 和 `GpuShaderDesc` 不再实现 `Send`。
请在使用它们的线程中创建；不含动态属性的 CPU processor 可用 `try_into_static()`
转换为可跨线程共享的 `StaticCPUProcessor`。

全局配置快照 getter 和全局 processor 缓存标志接口现在要求 `unsafe`：调用期间
必须协调所有可能访问当前配置或其持有对象的原生代码。快照及其派生对象若保留外部
IO proxy 或自定义变换状态，调用者还必须在其整个生命周期保证并发访问安全。
共享全局配置及原生浅拷贝接口有更强的别名和同步要求，详见英文
[迁移说明](MIGRATION.md)。

### 可失败枚举查询与动态缓存 ID

`FixedFunctionTransform::try_style` 和 `GpuShaderDesc::try_language` 会报告当前
接口级别无法表示的原生值；原有方法仍返回兼容的默认值。0.4.0 曾通过
`ShaderCacheIdPolicy` 支持动态缓存 ID，其迁移方式见上文。

### packed 图像指针步进填充

packed 原位、packed 到 packed 及 packed/平面混合转换通过仅拆分受影响区域
支持无填充尾部，每次最多复制一个像素；紧密正向 RGBA 保留原生快速路径。
后续区域发生错误时，较早的输出可能已被修改。

### 极大 RGBA 步长

RGBA 字节步长超过原生 C++ `int` 最大值时一般会被拒绝，避免 OCIO 的紧密布局
优化因整数截窄将极大步长误判为紧密像素。单像素浮点及 packed 字节接口会将有效的极大步长规范化，
因为不存在第二个像素。

### 平面图像尾部填充

正步长平面转换和原位接口通过拆分必要的尾部区域支持无尾部填充，不复制图像
数据。后续区域发生错误时，较早的目标区域可能已被修改。有符号步长的原位处理、
平面到平面及 packed/平面混合转换也支持无填充。

### 变换句柄安全

`TransformHandle` 现在是封闭 trait：外部安全实现可以伪造会被原生桥接层
解引用的指针。泛型约束和本库提供的变换类型不受影响；自定义实现请改用
本库的具体封装或 `Transform` 枚举。原生互操作仍可通过明确标注为 unsafe 的
底层接口进行。

### 日志回调同步

安全的日志回调安装和重置要求原生 OpenColorIO 2.5.2 或更新版本。更早的版本
没有将回调替换与并发日志同步，因此安全接口会返回错误且不会更改回调。能够排除
所有并发 OCIO 日志（包括本 crate 之外的原生代码）的应用，可改用对应的
`unsafe` `_unchecked` 接口，并遵守其安全要求。

### OpenColorIO 2.6

支持的原生库范围扩展至 `>= 2.4.1, < 2.7`。使用 `v2_6` 启用 2.6 API；
该 feature 同时启用 `v2_5`，并要求 OpenColorIO 2.6.0 或更新版本。
安装 2.6 不会自动启用 Cargo feature。使用外部 OCIO 时，参见[多行 GPU LUT 的兼容性说明](../STATUS.md#gpu-lut-compatibility)。

### 可编辑副本与回调

从配置取得的颜色空间、外观、命名变换、视图变换、上下文和规则都是可编辑副本。修改后要重新挂到父对象上才会生效；只读访问可用对应的 `try_const_*`。处理器的元数据也以可编辑副本返回。只读访问 Baker 的配置可用 `Baker::const_config`，无需复制。

修改全局配置副本后，用 `try_set_current_config` 显式安装。使用 `try_current_config_native_copy` 时，共享子变换的同步要求持续到副本及其派生句柄的生命周期结束；使用 `try_const_current_config_shared` 时，同步范围包括共享的全局配置及所有派生句柄。

安装或重置全局哈希回调现在要求 `unsafe`：替换期间须排除并发的原生文件哈希计算。自定义 `ConfigIOProvider` 的返回值改为 `Cow`，LUT 哈希按字节返回。`ShaderExtractionHooks::assemble` 返回 `Option<String>`，返回 `None` 即使用原生着色器组装逻辑。穷举匹配 `OcioError` 时需处理 `MissingFile`。

输出二进制 OCIOZ 归档时用 `Config::archive_to_bytes()` 或 `archive_to_writer()`；需要 YAML 文本时用 `Config::serialize()`。

## 0.3.0

`0.3.0` 相对 `0.2.1` 包含破坏性变更，`ocio-rs` 和 `ocio-sys` 同步升级。
支持的原生库范围为 `>= 2.4.1, < 2.6`；`v2_5` 将最低版本提高到 2.5.1。

### 明确选择后端和接口级别

```toml
[dependencies]
ocio-rs = { version = "0.3", features = ["system"] }
# 需要 2.5 接口时：features = ["system", "v2_5"]
# 需要源码构建时：features = ["bundled"]
```

0.3 在没有后端 feature 或旧式环境变量覆盖时使用 stub，不执行颜色处理。
`system` 要求已安装兼容库；`bundled` 构建 vendored 源码，并在同时启用两个
feature 时优先。真实后端失败直接报错。`OCIO_INSTALL_DIR` 明确请求真实安装；
`OCIO_RS_ENABLE_REAL=0/1` 保留为兼容覆盖项。发行版需要动态链接时，在构建
环境中设置 `OCIO_RS_LINK=dynamic`。必须使用系统库的插件不应启用 `bundled`。

此前默认可用的部分 2.5 API 现在需要 `v2_5`：包括 hue-curve grading、
interchange attributes、view/display 列表管理、Vulkan GLSL 4.6、uniform buffer
和 descriptor-set 设置。安全封装与低级 FFI 都遵循此规则；安装 OCIO 2.5
不会自动启用 Cargo feature，原有 2.5 用户需要显式 opt in。

### GPU 元数据

- `GpuTexture2D::binding_index` 和 `GpuTexture3D::binding_index` 改为 `Option<u32>`。
- `GpuUniform::buffer_offset` 改为 `Option<usize>`。
- `add_texture_2d` / `add_texture_3d` 改为返回 `Result<Option<u32>>`。

OCIO 2.4 可以成功插入纹理，但无法报告这些元数据。遇到 `None` 应由渲染器
采用自己的资源绑定策略，不能把它当作插入失败，也不能凭空假设一个 slot。
`Some(0)` 是有效 binding index。

### 原生数值修复

`Interpolation::Default` / `Best` 改用原生 `254` / `255`，旧值 `5` / `6`
无效。`OptimizationFlags` 的位位置和组合 preset 也已修正为 OCIO 的真实值。
删除了没有原生对应项的 `PAIR_IDENTITY_EXPONENT`；仅在语义匹配时使用
`PAIR_IDENTITY_GAMMA` 等原生 flag。持久化配置应存符号名，或迁移旧整数后再使用。
`DEFAULT` 现在匹配原生 `VERY_GOOD`；清除 `FAST_LOG_EXP_POW` 可请求更精确的计算。

### 构建与测试

`Config::color_spaces()` / `looks()` 现在返回真实的逗号分隔名称列表，空集合
返回空字符串。色彩空间列表按 config 顺序列出 active 项，与 OCIO 的
`getColorSpaces` 一致。旧实现误把 OCIO 对象 handle 当作字符串，并泄漏了 color-space set。
需要保留查询错误时，使用 `try_color_spaces()` / `try_looks()`。

系统发现使用 `system-deps`，支持 `opencolorio` / `OpenColorIO` pkg-config 名称。
纯 bundled 构建在 Windows 上不再需要 pkg-config。vendored minizip-ng 会使用
bundled classic zlib，不会被主机的 zlib-ng 干扰。stub 模式下真实 OCIO 测试
报告 ignored，由原生测试单独验证处理结果。

## 0.2.0

这一版将封装对齐到 OCIO 2.5.2。从更早版本升级时，主要改动如下：

| 范围 | 迁移方式 |
| --- | --- |
| GPU 资源 | 用 `textures_2d()`、`textures_3d()` 和 `uniforms()` 取得类型化资源。`texture_values()` 返回独立的向量。`clone_desc()` 保留配置；需要着色器资源时，在新描述符上重新提取。 |
| 显示与视图变换 | 用 `ReferenceSpaceType` 创建 `ViewTransform`，读写变换时指定 `ViewTransformDirection`。显示设备与视图的映射使用 `DisplayViewTransform`。 |
| 配置与元数据 | 用 `Processor::processor_metadata()` 获取 `ProcessorMetadata`。要知道命中了哪条文件规则，用 `color_space_from_filepath_with_rule_index()`。内置配置的 `config_by_name()` 返回配置对象，`config_yaml_by_name()` 返回文本。 |
| 调色与 LUT | 用 `value()`、`set_value()` 读写曲线快照。色相曲线使用 `HueCurveType` 和 `HSYTransformStyle`。LUT 长度和网格大小改用整数。 |
| 固定函数 | 如果存储过 `FixedFunctionStyle` 的整数值，按 OCIO 2.5.2 的枚举值迁移。仅向接受参数的样式传参。 |
| 输出 | 给 `Baker::bake()` 传入文件路径。要获取序列化的变换文本，使用 `GroupTransform::write_to_string()`。 |

旧的编号重载和底层访问方法可按对应方法的弃用说明替换。各版本记录见[更新日志](../CHANGELOG.md)；0.2 的逐项方法对照保留在[历史迁移指南](https://github.com/shaloong/ocio-rs/blob/v0.4.0/docs/MIGRATION_zh-CN.md#020)中。
