# Mochi Cursor / 墨池猫

开源、可扩展的跨平台桌面宠物运行时。角色素材、换装、动画、工具和资源规范开源；社交与游戏玩法独立于此仓库。官方 MOD 商店未来可分发免费及付费角色资源，不限制本地创作。

## 主线：分层 2D 骨骼 (R01d)

Rust + Tauri 2 + OpenBone 0.5.0 + Canvas2D。用原有黑猫插画拆分五个独立方向、镜像为八方向，另有卧睡姿态。身体与服饰分层，换装时复用动作和骨骼。

- 69 张透明图层，六套可编辑 OpenBone 文档，两个可独立混搭的头饰和颈饰组合。
- 九个站姿骨骼动作：idle, walk, run, left, right, both, purr, load, stretch；卧睡使用单独的骨架。
- 托盘切换头饰、颈饰、两套换装、尺寸及原始逐帧模式。
- 尚未完成的动作沿用旧逐帧素材（无配饰），有配饰时显示分层待机。并非所有动画已精修。
- 不执行角色包脚本，不读取键入内容，不上传屏幕或用户数据。

## 构建

需要 Node.js 22+、Rust stable 和 [Tauri 系统依赖](https://v2.tauri.app/start/prerequisites/)。

    cd apps/desktop
    npm ci
    npm run check-rig
    npm run export-rig
    npm run build
    cargo build --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol

Windows 推荐 MSVC。运行 mochi-desktop.exe；用 --smoke 验证内嵌渲染器实际绘制。

[分层骨骼开发与验证说明](docs/layered-desktop.md) · [实际渲染截图](docs/evidence/layered-r01d-runtime.jpg) · [开源与商用内容边界](docs/open-source-boundary.md)

## 当前验收范围

R01d 的 Windows x64 编译、原生绘制自检、23 项浏览器实际画面测试均已通过。尚未完成用户桌面交互、美术验收以及本次版本的 macOS/Linux 图形验收。macOS/Linux 手动编译工作流不在普通提交时自动执行；Linux 尚不支持全局 Wayland 输入。

## 历史方案

原始 Windows 2D 参考：powershell -File .\build.ps1，资源契约见 [character-pack-v1](docs/character-pack-v1.md)。R06 3D GLB 和 Blender 源文件及实验代码保留用于研究，不再是默认渲染方案。见 [R06 记录](docs/realtime-desktop.md)。

代码及文档 MIT；自有示例素材按 [素材许可](ASSETS-LICENSE.md) 提供。
