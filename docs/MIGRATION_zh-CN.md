# 迁移说明

## 0.5.0

`ocio-rs` 和 `ocio-sys` 同步升至 0.5。普通依赖写法为 `ocio-rs = "0.5"`，
默认提供基础 Rust 接口并执行真实颜色处理。

### Windows 动态库查找

构建不再把 DLL 复制到 Cargo 的共享输出目录。Windows 动态链接时，运行测试或
应用前请把 OCIO 安装的 `bin` 和所需依赖 DLL 目录加入 `PATH`。

### GPU creator 策略

已移除 `PersistentPolicyCreator`、`ShaderCacheIdPolicy`、`ShaderClonePolicy`、
`ShaderTextureControl` 及其专用的 `ocio-sys` 入口。普通 descriptor 提取和单次同步
GPU hooks 不变。

- 要跨次复用 Rust 状态，由应用持有，每次传给 `try_extract_with_hooks`。需要逐纹理
  决定存储方式或绑定位置时，将闭包传给 `try_extract_with_texture_control`。
  单次提取仍可使用 `ShaderTexturePolicy`。
- 提取前已知的缓存 ID 可通过该次调用的 `ShaderCreatorOptions` 传入，这不等于
  重写虚方法。若必须跨次使用同一个自定义 creator，或自定义虚方法 `getCacheID()`
  或 `clone()`，可用 `GpuShaderCreator::from_native_shared_ptr` 接入 C++ creator，
  再调用 `GPUProcessor::try_extract_to_creator`。这要求 OCIO C++ ABI 兼容，
  没有等价的纯 Rust 替代方式。

### 可移植的 C 字符类型

底层 C `char` 参数、返回值和回调指针由 `i8` 改为 `std::ffi::c_char`；显式标注
类型的 `ocio-sys` 调用和回调需要同步调整。这样可匹配 Linux ARM64 等平台的
无符号 C `char`，保持原生 C ABI；字节缓冲区仍使用 `u8`。

### 后端与版本选择

默认后端先探测系统 OpenColorIO `>= 2.4.1, < 2.7`，未找到时构建 bundled 2.6.0；真实
后端构建失败不会静默回退到 stub。选择 `system` 可要求系统库，选择 `bundled`
可强制源码构建。关闭默认 feature 且未选择后端时，要求系统库。

要使用 2.6 专有接口并保留自动后端，设置
`ocio-rs = { version = "0.5", features = ["v2_6"] }`，此时不再接受系统 2.4/2.5。
`v2_5` 则要求 2.5.1 或更新版本。指定无效源码目录会报错，不再静默换用 vendored 源码。

仅供测试的 stub 必须使用 `default-features = false, features = ["stub"]`。
`stub` 与 `auto`、`system`、`bundled` 不可同时启用，包括被其他依赖合并启用的
情况。旧脚本使用 `OCIO_RS_ENABLE_REAL=0` 时也须关闭默认 feature；建议改用
显式 `stub`。因此 `--all-features` 不是有效的后端组合，需分别测试真实与 stub
后端。docs.rs 显式使用 stub，不执行原生 OCIO。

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
接口级别无法表示的原生值；已有的非可失败方法保留兼容回退。0.4.0 曾通过
`ShaderCacheIdPolicy` 支持动态缓存 ID，其迁移方式见上文。

### packed 图像指针步进填充

packed 原位、packed 到 packed 及 packed/平面混合转换通过仅拆分受影响区域
支持无填充尾部，每次最多复制一个像素；紧密正向 RGBA 保留原生快速路径。
后续区域发生错误时，较早的输出可能已被修改。

### 极大 RGBA 步长

RGBA 字节步长超过原生 C++ `int` 最大值时一般会被拒绝，避免 OCIO 的紧密布局
优化因整数截窄将极大步长误判为紧密像素。要解除这一保守限制，后续需要单独的
安全处理路径。单像素浮点及 packed 字节接口会将有效的极大步长规范化，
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
安装 2.6 不会自动启用 Cargo feature。后端选择及外部 GPU LUT 限制见 README。
下方 0.3.0 章节描述该版本发布时的兼容范围。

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

没有后端 feature 或旧式环境变量覆盖时仍使用 stub，不执行颜色处理。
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
报告 ignored，不能把 stub 测试成功当作原生行为验证。

以下章节记录更早版本；当前后端约定以 0.5.0 章节为准。

## 0.2.0

`0.2.0` 是 alpha 阶段的破坏性清理：安全 Rust 层优先对齐 OpenColorIO 2.5.2 的真实模型，不继续保留此前生成层里的错误兼容 shim。

`0.2.0` 应被视为"基本可用的早期版本"：核心 OCIO 2.5 Rust 绑定已广泛就绪、有 C++ bridge 支撑、可供早期用户使用，但更深层的边界情况可靠性工作仍在后续版本中继续。它尚不能被当作所有 C++ OpenColorIO 工作流或所有边缘生产环境的直接替代品。

### GPU shader descriptor

`GpuShaderDesc` 现在暴露类型化的 GPU 资源：

- 使用 `textures_2d()` / `texture_2d(index)` 获取 1D/2D texture 元数据和值。
- 使用 `textures_3d()` / `texture_3d(index)` 获取 3D texture 元数据和值。
- 使用 `uniforms()` / `uniform(index)` 获取 uniform 元数据和值。
- `texture_values(index)` 现在返回拥有所有权的 `Vec<f32>`。
- 数量、binding index、uniform buffer size 等接口返回明确的 Rust 整数类型，不再返回指针形状的兼容值。

bundled 真实 OCIO 验证现在也会覆盖真实 shader 提取。按当前 Rust wrapper 语义：

- language、function name、pixel name、resource prefix 等描述符配置会在安全 API 中正常往返；
- 提取出的 shader text、uniform、texture 会通过结构化 accessor 做一致性验证；
- `clone_desc()` 会保留描述符配置，但不应被视作“已经提取好的 shader payload 的深拷贝”。

### ViewTransform

`ViewTransform` 已收敛到 OCIO 的真实定义：

- 用 `ViewTransform::create(ReferenceSpaceType)` 创建。
- 用 `transform(direction)` 和 `set_transform(transform, direction)` 按 `ViewTransformDirection` 读写 transform。
- category 相关操作使用 `has_category`、`add_category`、`remove_category`、`num_categories`、`category(index)`、`clear_categories`。

display/view/looks/rule 相关 helper 不再属于 `ViewTransform`。这类映射请使用 `DisplayViewTransform`。

### Processor metadata

`ProcessorMetadata` 现在作为独立的安全 Rust wrapper 存在，不再与 `FormatMetadata` 混淆。
使用 `Processor::processor_metadata()` 获取；bundled 覆盖验证了独立的 file/look 变更以及从真实
processor 提取元数据的行为。

### Config 和文件规则

`Config::processor`、`Config::processor_with_context`、`Config::processor_from_configs` 现在调用真实 OCIO processor API。

`Config::serialize()` 返回 `Result<Option<String>>`，内容为 OCIO YAML。
OCIOZ 归档是二进制数据，应使用 `Config::archive_to_bytes()` 或
`Config::archive_to_writer()`。已弃用的文本归档接口现在会对二进制数据报错，
而不是静默截断。返回自有数据的接口在 stub 模式下返回 `Ok(None)`，并传播原生错误。

`color_space_from_filepath_by_ref_type` 替换为：

```rust
let (color_space, rule_index) = config
    .color_space_from_filepath_with_rule_index(path)
    .expect("file rules should resolve a color space");
```

这与 OCIO 的 file rules 模型一致，会同时返回解析出的 color space 名称和命中的 rule index。

旧的 `get_color_space_from_filepath_by_ref_type()` 入口仅作为 deprecated compatibility alias 保留。需要 file-rule 解析细节时优先使用 `color_space_from_filepath_with_rule_index()`，仅需解析后的 color space 名称时使用 `color_space_from_filepath()`。

`Config` 中旧的 `get_processor_v*` 重载命名也在逐步淘汰，改用更清晰的 Rust 名称。迁移时优先使用 `processor()`、`processor_with_context()`、`processor_display()`、`processor_display_with_context()`、`processor_from_transform_default_direction()`、`processor_from_transform()`、`processor_from_transform_with_context()`、`processor_named_transform()`、`processor_named_transform_with_context()`、`processor_named_transform_name()` 和 `processor_named_transform_name_with_context()`。

### Grading 和 LUT

`GradingPrimaryTransform::create(style)` 与 `GradingToneTransform::create(style)` 现在会按指定 style 创建真实 OCIO transform。`value()` / `set_value()` 会复制真实 OCIO 字段，不再返回默认零值。

`GradingRGBCurveTransform::create(style)` 与 `GradingHueCurveTransform::create(style)` 现在也会创建真实 OCIO transform。Hue 曲线现在使用 `HueCurveType` 与 `HSYTransformStyle`，不再复用 `RGBCurveType`，也不再暴露不属于 OCIO Hue 曲线模型的 `bypass_lin_to_log` helper。`DynamicProperty::grading_hue_curve_*` 系列方法也改为使用 `HueCurveType`。

`Lut1DTransform::set_length` 与 `Lut3DTransform::set_grid_size` 现在通过 C ABI 传递明确的整数值。

动态属性这条链现在也有了 bundled 真实运行时验证：

- `Processor::dynamic_property(DynamicPropertyType::Exposure)` 暴露的是创建 `CPUProcessor` 时的动态曝光种子值；
- 每个创建出来的 `CPUProcessor` 在创建后拥有自己的运行时动态属性状态，并会真实影响 CPU 像素结果。

CPU 执行 helper 也已经超出 smoke test 覆盖范围。`CPUProcessor::apply_rgb(a)_pixels`
与 `CPUProcessor::apply_rgb(a)_packed_bit_depth(..., BitDepth::F32, ...)` 现在会对真实
matrix processor 做 bundled 行为验证，包括带 padding 的 RGB/RGBA buffer 上的 stride 保持行为。

### FixedFunction 和 LogCamera

`FixedFunctionStyle` 现在严格匹配 OpenColorIO 2.5.2 的枚举值。此前如果持久化过整数枚举值，需要迁移旧整数，不要直接复用。

`FixedFunctionTransform::create_with_params` 现在遵循 OCIO 的参数校验。只有接受参数的 style 才能传参数，例如 `FixedFunctionStyle::Rec2100Surround` 需要一个 gamma 参数。

`LogCameraTransform::create(lin_side_break_values)` 现在会把 break values 传给 `LogCameraTransform::Create`，参数不再被忽略。

### BuiltinConfigRegistry

`BuiltinConfigRegistry::config_by_name` 和 `config_by_index` 现在返回通过 `Config::CreateFromBuiltinConfig` 创建出的真实 `Config`。

如果需要内置 config 的原始 YAML 文本，请使用 `config_yaml_by_name` 或 `config_yaml_by_index`。

### Bundled 构建

Windows bundled 构建现在强制使用 Release CMake profile，并优先链接 Release transitive libraries，避免 Rust 测试运行 bundled OCIO 时遇到 Debug CRT 不匹配。

0.2 发布包包含上游 OpenColorIO 源码树和传递依赖，用于离线 bundled 构建。
当前后端选择见 0.5.0 章节。上面的 0.3.0 GPU 元数据说明记录当时的变更。

### Baker 输出

`Baker::bake()` 现在真正将参数视为 Rust 空间中的文件系统路径。OCIO stream 输出
先通过 `Baker::bake_to_string()` 收集，再由 Rust 写入磁盘。`bake_to_string()` 返回
`Result<Option<String>>`：只有 stub 模式使用 `Ok(None)`，OCIO bake 失败会返回 `Err`。
旧的 ABI 接线将路径指针传入 `ostream*` 槽位，在 real OCIO 模式下不可靠。

### GroupTransform 写入

`GroupTransform` 现在有安全的 `write_to_string(&Config, format_name)` helper，
用于 OCIO 的序列化 transform 输出。旧的低级 `write(...)` 入口仍为 `unsafe`，
供需要直接提供原始 ABI 对象的调用者使用。

### Grading 曲线值

`GradingRGBCurveTransform` 和 `GradingHueCurveTransform` 现在暴露安全的
Rust 值快照：

- 使用 `value()` 读取曲线数据到 Rust 结构体。
- 使用 `set_value(&...)` 从 Rust 结构体替换曲线数据。

旧的原始 handle accessor 现在明确标记为 raw/deprecated escape hatch，
不再作为主 API 呈现。

### Raw ABI escape hatch

多个仍需 OCIO 拥有的外部对象的 API 仍然可用，但在 Rust 层中现在明确
标记为 deprecated/raw escape hatch，而非看似普通安全 wrapper。

包括：viewing-rules handles、config-IO proxy handles、旧版 context-var
指针重载、原始 CPU image-descriptor 入口，以及原始 GPU shader-creator 提取。

附加的兼容别名如 `GradingPrimaryTransform::copy_value`、
`GradingPrimaryTransform::set_value_from_f64`、
`GradingToneTransform::copy_value` 和
`GradingToneTransform::set_value_from_f64` 也已 deprecated，
改用更清晰的 `value()` / `set_value(...)` 方法。

同样的清理现在也适用于 processor wrapper 中剩余的 C 风格兼容入口。
优先使用 `CPUProcessor::apply_rgb_packed_bit_depth` /
`apply_rgba_packed_bit_depth`（配合 `BitDepth` 枚举）、
`CPUProcessor::dynamic_property` / `has_dynamic_property_kind`
（配合 `DynamicPropertyType`），以及结构化的 `GpuShaderDesc` accessor
如 `uniform()`、`uniforms()`、`texture_2d()`、`textures_2d()`、
`texture_3d()` 和 `textures_3d()`。

`GpuShaderDesc` 中旧的 `get_*` / `copy*` 兼容 helper 也遵循同样的模式。
优先使用 `uniform_value_count()`、`uniform_values_f32()`、
`uniform_values_i32()`、`texture_value_count()`、
`texture_3d_value_count()`、`texture_3d_values()` 和
`texture_3d_shader_binding_index()`。

动态属性发现也在向类型化枚举靠拢。迁移 `0.2` 调用点时，优先使用
`Processor::has_dynamic_property_kind()` 和
`CPUProcessor::has_dynamic_property_kind()`（配合 `DynamicPropertyType`），
而非基于原始整数的检查。

Display/view 元数据 helper 也遵循同样的路径。优先使用
`display_view_rule()`、`display_view_description()`、
`default_view_transform_name()` 等，而非对应的 `get_*` 形式。

同样的清理现在也适用于长期存在的 transform metadata 别名。
`format_metadata_v1()` / `format_metadata_v2()` 和
`GroupTransform::get_transform_v1()` 仍然可用于兼容，但应被视为
`format_metadata()` 和 `transform()` 的 deprecated alias。

`GroupTransform` 本身现在遵循 wrapper 层其余部分的命名风格：
优先使用 `transform(index)` 而非 `get_transform()` / `get_transform_v1()`。

Processor 和 config 枚举 wrapper 也在向更清晰的 Rust 名称收敛。
优先使用 `Processor::optimized_processor_bitdepth()`、
`Processor::optimized_cpu_processor_bitdepth()`、
`GPUProcessor::extract_shader_info()`、`Config::num_color_spaces()`、
`Config::color_space_name_by_index()`、`Config::num_named_transforms()` 和
`Config::named_transform_name_by_index()`，而非旧的 `*_v1` 兼容别名。

Display/view 配置遵循同样的模式。优先使用
`Config::default_view()`、`num_views()`、`view()`、`add_display()`、
`add_display_view_detailed()`、`virtual_display_num_views()` 和
`virtual_display_view()`，而非旧的 `get_*_v1`、`get_*_v2` 和
`add_display_view_v1/v2` 兼容名称，除非你确实需要那些 OCIO-shaped 重载。

active-display 和 display-enumeration helper 也遵循同样路径：
优先使用 `active_display()`、`active_view()`、`num_displays_all()`、
`display_all()` 和 `display_all_index()`，而非旧的 `get_active_*` 和
`get_*_all` 名称。

Multi-config processor 重载现在也有描述性 Rust 名称。
优先使用 `processor_from_color_spaces()`、
`processor_from_configs_with_contexts()`、
`processor_from_configs_with_interchange()` 等，而非旧的
`get_processor_v1` 和 `get_processor_from_configs_v*` 编号。

同样的命名清理现在也适用于常见查找 helper。优先使用
`color_space()`、`color_space_index()`、`look()`、`named_transform()`、
`named_transform_index()`、`view_transform()`、
`processor_to_builtin_color_space()` 和
`processor_from_builtin_color_space()`，而非旧的 `get_*` 变体。

Crate 级别和工具入口也遵循同样模式。优先使用
`current_config()`、`Config::config_io_proxy()`、
`Context::config_io_proxy()`、`Baker::num_formats()`、
`Baker::format_name_by_index()` 和
`Baker::format_extension_by_index()`，而非对应的 `get_*` 兼容名称。

Config 中需要外部 OCIO config、interchange、view 或 virtual-view 描述符
指针的 helper 仍可用于 ABI 互操作，但不再作为普通 Rust 原生 API 呈现。

### Legacy GPU 优化

`Processor::optimized_legacy_gpu_processor()` 仍然可用于 OCIO 旧版 LUT-baking
GPU 路径，但在 Rust API 中已标记为 deprecated。OCIO 2.5 工作流优先使用
`optimized_gpu_processor()` 或 `default_gpu_processor()`。
