# Qimen (奇门)

基于 Rust 的高性能 Android 自动化控制引擎。

## 项目结构
- `crates/qimen-core`: 核心引擎 (ADB, OpenCV, 输入控制)
- `crates/qimen-protocol`: 通用协议定义
- `plugins/sanguosha-bot`: 三国杀业务逻辑插件
- `services/qimen-cli`: 命令行调试工具

## 快速开始

### 1. 环境准备
确保已安装 `adb` 和 `opencv`:
```bash
brew install opencv
```

### 2. 配置环境变量 (macOS)
```bash
export LIBCLANG_PATH="/opt/homebrew/Cellar/llvm/21.1.3/lib"
export PKG_CONFIG_PATH="/opt/homebrew/opt/opencv/lib/pkgconfig"
```

### 3. 运行调试
```bash
cargo run -p qimen-cli
```

## 注意事项
- 请确保手机已连接并开启 ADB 调试。
- 业务逻辑依赖 `assets/sanguosha/` 下的模板图片。
- 建议从截屏中剪裁出关键按钮作为模板以提高匹配率。
