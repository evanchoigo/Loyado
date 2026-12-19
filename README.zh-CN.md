# Loyado

[English](./README.md) | 简体中文 | [项目主页](https://evanchoigo.github.io/Loyado/)

> **Lo**calhost + **Yado**（日语「宿」，对应英文 Host）——本地 Web 应用安静停靠的小宿。

[![License: MIT](https://img.shields.io/badge/License-MIT-teal.svg)](./LICENSE)
[![Platform: macOS](https://img.shields.io/badge/Platform-macOS-slate.svg)](#快速开始)
[![Built with Tauri v2](https://img.shields.io/badge/Tauri-v2-blue.svg)](https://v2.tauri.app)

**Loyado** 是一款轻量级原生 macOS 桌面应用（Tauri v2 + Rust + React），用于把本地多个 Node.js Web 项目统一收纳管理，并自动通过 `http://<应用名>.localhost` 访问——无需修改 `/etc/hosts`，也不用再翻找目录或记忆端口号。

应用内置零依赖 **MCP Server**、**CLI** 与标准化 **Agent Skill**，支持在 Antigravity、Cursor、Claude Code、Codex 等 AI Agent 中一句话零配置添加、启动并排查本地 Web 服务。

![Loyado 交互流程演示](./docs/media/loyado-demo.gif)

---

## 核心特性

- **统一应用管理**：集中管理多个本地 Node.js Web 项目，支持一键启停、重启与彻底清理子进程。
- **自动 `*.localhost` 路由**：内置 HTTP / WebSocket（含 HMR）反向代理，通过 `http://<应用名>.localhost` 访问，无需修改 `/etc/hosts`。
- **免端口号访问**：支持一键启用本机 80 端口转发，彻底告别端口号。
- **Node.js 自动识别**：自动识别 `package.json` 脚本、框架、包管理器、`nvm` 环境与实际监听端口。
- **实时日志与快捷入口**：实时查看各应用终端输出，一键打开浏览器、编辑器、终端或项目目录。
- **AI Agent 联动**：内置 MCP Server、CLI 与 Agent Skill，可在 Antigravity、Cursor、Claude Code、Codex 中直接添加与控制应用。
- **多语言支持**：内置 8 种主流语言并自动跟随系统语言。

---

## 界面预览

| 中文工作台（浅色） | 深色外观 |
| :---: | :---: |
| ![Loyado 中文主工作台](./docs/media/workbench-zh.png) | ![Loyado 深色主工作台](./docs/media/workbench-dark.png) |

| 顶部菜单栏（浅色 / 深色） | AI Agent 一键联动（MCP / Skill） |
| :---: | :---: |
| ![Loyado 顶部菜单栏](./docs/media/tray-popover.png) | ![Loyado AI Agent 联动](./docs/media/agent-integration.png) |

---

## 快速开始

### 下载预编译安装包（macOS）

前往 [GitHub Releases](https://github.com/evanchoigo/Loyado/releases/latest) 下载最新的 Universal `.dmg` 安装包（同时支持 Apple Silicon 与 Intel Mac），将 `Loyado.app` 拖入「应用程序」文件夹即可。

> 未签名开源构建首次打开时，如遇 macOS 提示「已损坏」或「无法验证开发者」，在终端执行一次：
> ```bash
> xattr -cr /Applications/Loyado.app
> ```

### 从源码构建

#### 环境要求

- macOS（Apple Silicon 或 Intel）
- [Node.js](https://nodejs.org/) >= 20 与 [pnpm](https://pnpm.io/)
- [Rust](https://rustup.rs/) stable 工具链
- Xcode Command Line Tools（`xcode-select --install`）

### 开发模式运行

```bash
pnpm install
pnpm tauri dev
```

### 打包 macOS 桌面应用（`.app`）

```bash
pnpm tauri build --bundles app
```

打包产物位于：

```text
src-tauri/target/release/bundle/macos/Loyado.app
```

建议将 `Loyado.app` 拖入 `/Applications` 后打开；点击左下角「配置免端口路由」完成一次性 `pf` 授权后，即可直接免端口号访问 `http://<应用名>.localhost`。

---

## AI Agent 联动（MCP Server 与 Skill）

打开 **Loyado → 偏好设置 → AI Agent 联动**（或点击左下角机器人图标），点击对应 Agent（**Antigravity** / **Cursor** / **Claude Code** / **Codex**）右侧的「一键配置」即可完成接入。

配置完成后，可直接对 AI Agent 说：

- 「把这个项目添加到 Loyado 并启动」
- 「把当前项目以 `admin.localhost` 启动到 Loyado」
- 「查看 Loyado 里 `api` 应用最近的报错日志」

### 内置 MCP 工具（`loyado --mcp`）

| 工具名 | 说明 |
| :--- | :--- |
| `loyado_add_app` | 零配置添加（或按同目录更新）并立即启动；仅需传 `cwd`，名称、子域名、脚本与包管理器均自动识别 |
| `loyado_list_apps` | 列出所有受管应用、运行状态、`*.localhost` 地址、监听端口与目录 |
| `loyado_inspect_project` | 预览指定目录的 `package.json` 脚本、框架、包管理器与推荐子域名 |
| `loyado_update_app` | 按 slug 或 ID 修改应用路由名、脚本、端口模式、附加参数或环境变量 |
| `loyado_remove_app` | 停止并移除应用（不会删除本地项目文件） |
| `loyado_start_app` | 启动应用并返回可访问的 `*.localhost` 地址与实际监听端口 |
| `loyado_stop_app` | 安全停止应用及其完整进程组 |
| `loyado_restart_app` | 重启应用 |
| `loyado_get_logs` | 读取应用最近日志（自动剥离 ANSI 控制符，便于 Agent 定位报错） |

内置 MCP 资源：`loyado://apps`（所有受管应用的实时 JSON 快照）。

### 通用 MCP JSON 配置

```json
{
  "mcpServers": {
    "loyado": {
      "command": "/Applications/Loyado.app/Contents/MacOS/loyado",
      "args": ["--mcp"]
    }
  }
}
```

### 独立 CLI 与 Agent Skill

仓库同时提供标准化 [Agent Skill](./agent-skill/loyado/SKILL.md)，也支持直接调用内置 JSON CLI：

```bash
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli add /path/to/project
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli list
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli logs my-app --tail 80
```

---

## 配置文件与系统路径

| 用途 | 路径 |
| :--- | :--- |
| 应用与偏好配置 | `~/Library/Application Support/dev.loyado.manager/config.json` |
| 本地控制接口鉴权令牌（`0600`） | `~/Library/Application Support/dev.loyado.manager/control.json` |
| 可选 macOS `pf` 转发规则 | `/etc/pf.anchors/com.loyado.proxy` |
| 可选开机自启 LaunchDaemon | `/Library/LaunchDaemons/com.loyado.pf.plist` |

如需清理可选的 80 端口转发规则，直接在「偏好设置 → 通用与路由 → 卸载规则」中一键移除即可。

---

## 技术栈

- **桌面端与后端**：[Tauri v2](https://v2.tauri.app)、Rust、Tokio、Hyper v1
- **前端界面**：React 19、TypeScript、Vite 6、Tailwind CSS v4、Lucide Icons

---

## 开源协议

本项目基于 [MIT License](./LICENSE) 开源。
