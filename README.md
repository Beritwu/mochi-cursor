# Mochi Cursor / 墨奇猫咪

一个开源、可扩展的桌面休闲宠物与鼠标伙伴运行时。公开部分包括角色资源规范、动作规则、透明桌面宿主和基础猫咪素材。不包含商业商城、社交结算、付费币、Joi 远程管理或任何账号服务。

## 实时 3D 原型

统一主线：**Rust + Tauri 2 + Three.js + GLB**。黑猫使用用户确认的 R05d 插画式造型和 R06 基础骨骼，采用平涂贴面眼睛和本地透明描边。原 2D 角色包保留为兼容路径。

目前为开发预览，不是正式发行版：

- Windows 透明、不抢焦点、点击穿透的桌面宿主；默认 96px，托盘可切换 64/96/128px、2D/3D、显示和隐藏。
- 50 骨骼关节，7 个动画（idle / walk / run / sit / sleep / left / right）和一个独立趴卧保持姿态 lie。
- 另外 8 个尚未完成的 3D 动作使用已存在的 2D 资源，不以待机假装完成。
- 站姿、坐姿、卧姿之间目前明确切换；自然过渡、走跑打磨还需要继续验收。
- 不读取键盘、不记录鼠标输入、不读取屏幕、不上传数据。

### 从源码构建

需要 Node.js 22+、Rust stable 和 [Tauri 系统依赖](https://v2.tauri.app/start/prerequisites/)。

    cd apps/desktop
    npm ci
    npm run check-model
    npm run build
    cargo build --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol

Windows 推荐 MSVC。运行生成的 mochi-desktop.exe，托盘可以退出。隐藏启动测试使用 --smoke 验证实际 WebGL 像素。更多细节见 [实时桌面开发文档](docs/realtime-desktop.md)。

### 跨平台状态

Windows x64 开发构建和隐藏初始化/实际像素检查已运行通过。Windows 真人鼠标交互、macOS 和 Linux 图形桌面仍需实机验收。macOS/Linux 的编译 CI 为手动触发，不会因文档提交自动启动。Linux 当前仅尝试 X11，全局 Wayland 输入不受支持。

## Windows 2D 兼容参考版

支持桌面透明点击穿透、两套示例角色、16 个动作和 8 方向规则。保留独立参考构建：

    powershell -File .\build.ps1

双击 Mochi.exe，托盘退出。自定义 PNG 角色包参考 [角色包契约](docs/character-pack-v1.md)。

## 测试和资产

    cargo test --manifest-path crates/mochi-core/Cargo.toml --locked

Rust 规则内核 5 项测试通过。初始 Windows 2D 版本已通过 360 项断言、160 张 PNG 解码、4096 次资源选择。初版 3D 不声称已完成全部动作、游戏、双人社交或商业化。

代码 MIT，示例资产见 [ASSETS-LICENSE.md](ASSETS-LICENSE.md)。R06 可编辑 Blender 源文件存放在 art/3d，运行资产在 apps/desktop/public/models。
