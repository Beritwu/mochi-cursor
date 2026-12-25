# Mochi Cursor / 桌面猫咪

一个开源的轻量桌面休闲宠物运行时。免费桌宠本体、可扩展角色包、鼠标互动和动作规则；不包含商业商城、钱包、创作者结算、Joi 或远程任务管理。

**技术方向（已定）**：Rust 共享规则内核 + Tauri 2 桌面外壳 + Three.js 实时低模 3D / GLB 角色为主；PNG 2D 渲染作为低功耗兼容模式。此仓库第一批提交是实际可运行的 Windows 原生参考版和已通过测试的 Rust 共享核心。Tauri 三端壳与 GLB 动画绑定仍在实施，不能将当前参考程序说成正式三端 3D 版。

## 现有 Windows 可运行版
- 黑猫、橘猫、本地角色包加载/替换、16种动作、八方向。
- 原系统光标不变，透明宠物点击穿透；托盘切换角色、大小、声音、勿扰和彩色热点。
- 不监听键盘、不记录具体输入内容，不读取屏幕内容，不上传数据。
- Windows 10/11 x64；系统自带 .NET Framework 4.x 编译器，PowerShell 构建。

在仓库目录运行：
    
    powershell -File .\build.ps1

双击 Mochi.exe；托盘右键退出。编译输出不纳入源码仓库。
新角色包请参照 packs/black/manifest.json 或 docs/character-pack-v1.md。

## Rust 共享规则内核

    cargo test --manifest-path crates/mochi-core/Cargo.toml

Windows GNU LLVM 混合环境若缺 libgcc，可选已安装的 MSVC 工具链：

    cargo +stable-x86_64-pc-windows-msvc test --manifest-path crates/mochi-core/Cargo.toml

核心不依赖任何操作系统或第三方 crate，当前覆盖位置、点击、方向、动作状态、动画资源路由和镜像规则。此内核后续接入 Tauri 2 桌面外壳。

## 验收状态

| 项目 | 状态 |
| --- | --- |
| Windows 原生2D参考版 | 360项规则/路径断言，2示例角色包160 PNG解码，4096动画资源选择通过 |
| 新增自定义角色包 | 隔离副本真实加载第3个包，240 PNG和6144资源选择通过；拒绝路径越界 |
| Rust共享内核 | Windows MSVC实际运行5测试通过 |
| Linux / macOS | 原生兼容调查及参考实现推进；正式Tauri桌面运行需实际验收 |
| 实时GLB角色与3D动画 | 后续主线施工，不是本次已交付功能 |
    
初始示例中前斜方向走跑各8绘制帧，其余六方向还为2关键帧。项目主要目标是可复用动作资产和桌面轻量体验，不将测试通过等同于人工体验或完整功能验收。

代码 MIT；示例美术音效单独见 ASSETS-LICENSE.md。现有猫咪原画独立创作，不使用外部项目代码或美术。
