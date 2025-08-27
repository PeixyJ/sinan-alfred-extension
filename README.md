# Sinan Alfred Extension

一个用于 Alfred 的 Sinan 书签搜索扩展，可以快速搜索和访问你保存的 Sinan 书签。

## 功能特性

- 🔍 快速搜索 Sinan 书签
- 🚀 与 Alfred 无缝集成
- 📖 支持关键词搜索
- ⚡ 基于 Rust 构建，性能优异

## 安装要求

- macOS 系统
- Alfred 4 或更高版本（需要 Powerpack）
- Rust 工具链（用于编译）

### Alfred 4 或更高版本

![CleanShot 2025-08-27 at 13.44.56@2x.png](CleanShot%202025-08-27%20at%2013.44.56%402x.png)

1. 在 Alfred输入 bm 空格后即可输入关键词进行搜索
2. 直接使用热键 Command + b 直接进行搜索

### 使用示例

```bash
# 基本使用
./sinan-alfred-extension -k YOUR_API_KEY --search "rust"

# 指定自定义服务器
./sinan-alfred-extension -k YOUR_API_KEY -s https://your-server.com --search "programming"
```

## Alfred 集成

1. 打开 Alfred 偏好设置
2. 进入 Workflows 页面
3. 创建新的 Workflow
4. 添加 Script Filter，设置如下：
    - Language: `/bin/bash`
    - Script:
   ```bash
   /path/to/sinan-alfred-extension -k YOUR_API_KEY --search "{query}"
   ```
5. 连接 Open URL action 来打开选中的书签

## 获取 API Key

要使用此扩展，你需要一个 Sinan API Key：

1. 访问 [Sinan](https://sinan.host)
2. 登录你的账户
3. 在设置页面生成 API Key

## 开发

### 项目结构

```
src/
├── main.rs                 # 主程序入口
├── api.rs                  # API 请求处理
├── alfred_result_items.rs  # Alfred 结果格式化
└── result.rs              # 数据结构定义
```

### 依赖

- `serde` - 序列化/反序列化
- `serde_json` - JSON 处理
- `clap` - 命令行参数解析
- `reqwest` - HTTP 客户端
- `tokio` - 异步运行时

## 编译安装

1. 克隆仓库

```bash
git clone https://github.com/yourusername/sinan-alfred-extension.git
cd sinan-alfred-extension
```

2. 编译项目

```bash
cargo build --release
```

3. 编译完成后，可执行文件位于 `target/release/sinan-alfred-extension`

## 配置

### 命令行参数

- `-k, --key <KEY>` - **必需**：你的 Sinan API Key
- `-s, --server <SERVER>` - 可选：Sinan API 服务器地址（默认：`https://api.sinan.host`）
- `--search <SEARCH>` - 可选：搜索关键词（默认：`hafo`）

### 运行测试

```bash
cargo test
```

### 开发环境运行

```bash
cargo run -- -k YOUR_API_KEY --search "test"
```

## 许可证

MIT

## 贡献

欢迎提交 Issue 和 Pull Request！

## 作者

**PeiXinyi** - *项目创建者* - [GitHub](https://github.com/peixinyi)

## 链接

- [Sinan](https://sinan.host)
- [Alfred](https://www.alfredapp.com/)