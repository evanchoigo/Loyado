# Loyado

English | [简体中文](./README.zh-CN.md) | [Website](https://evanchoigo.github.io/Loyado/)

> **Lo**calhost + **Yado** (宿, Japanese for *inn / host*) — a quiet home for your local web apps on macOS.

[![License: MIT](https://img.shields.io/badge/License-MIT-teal.svg)](./LICENSE)
[![Platform: macOS](https://img.shields.io/badge/Platform-macOS-slate.svg)](#quick-start)
[![Built with Tauri v2](https://img.shields.io/badge/Tauri-v2-blue.svg)](https://v2.tauri.app)

**Loyado** is a lightweight native macOS desktop app (Tauri v2 + Rust + React) that manages all your local Node.js web apps in one place and routes them automatically to clean `http://<app>.localhost` URLs — without editing `/etc/hosts` or memorizing port numbers.

It also ships with a built-in zero-dependency **MCP Server**, **CLI**, and **Agent Skill**, so your AI coding agents (Antigravity, Cursor, Claude Code, Codex) can register, launch, and debug local apps in a single sentence.

![Loyado interactive workflow demo](./docs/media/loyado-demo.png)

---

## Features

- **Unified App Management**: Centralize local Node.js web apps with one-click start, stop, restart, and clean process cleanup.
- **Automatic `*.localhost` Routing**: Access apps via `http://<app>.localhost` with a built-in HTTP & WebSocket/HMR reverse proxy and no `/etc/hosts` edits.
- **Port-Free Access**: Optional one-click port 80 forwarding so you can drop port numbers entirely.
- **Smart Node.js Detection**: Auto-detects `package.json` scripts, frameworks, package managers, `nvm` environments, and active listening ports.
- **Live Logs & Quick Open**: Stream real-time console output per app and open projects in your browser, editor, terminal, or Finder.
- **AI Agent Integration**: Built-in MCP Server, CLI, and Agent Skill to add, control, and debug apps directly from Antigravity, Cursor, Claude Code, or Codex.
- **Multi-Language Support**: 8 built-in languages with automatic system locale detection.

---

## Screenshots

| Light Mode | Dark Mode |
| :---: | :---: |
| ![Loyado Light Workbench](./docs/media/workbench-light.png) | ![Loyado Dark Workbench](./docs/media/workbench-dark.png) |

| Menu Bar Popover (Light & Dark) | AI Agent Integration (MCP & Skill) |
| :---: | :---: |
| ![Loyado Menu Bar Popover](./docs/media/tray-popover.png) | ![Loyado AI Agent Integration](./docs/media/agent-integration.png) |

---

## Quick Start

### Download Prebuilt Installer (macOS)

Download the latest Universal `.dmg` (Apple Silicon & Intel) from [GitHub Releases](https://github.com/evanchoigo/Loyado/releases/latest) and drag `Loyado.app` into `/Applications`.

> For unsigned open-source builds, if macOS Gatekeeper blocks the first launch, run once:
> ```bash
> xattr -cr /Applications/Loyado.app
> ```

### Build from Source

#### Prerequisites

- macOS (Apple Silicon or Intel)
- [Node.js](https://nodejs.org/) >= 20 & [pnpm](https://pnpm.io/)
- [Rust](https://rustup.rs/) stable toolchain
- Xcode Command Line Tools (`xcode-select --install`)

### Run in Development Mode

```bash
pnpm install
pnpm tauri dev
```

### Build macOS `.app` Bundle

```bash
pnpm tauri build --bundles app
```

The built application bundle is output to:

```text
src-tauri/target/release/bundle/macos/Loyado.app
```

Drag `Loyado.app` into `/Applications`, launch it, and optionally click **Enable port-free routing** in the bottom-left footer to enable port-80 `http://<app>.localhost` URLs.

---

## AI Agent Integration (MCP Server & Skill)

Open **Loyado → Preferences → AI Agent Integration** (or click the robot icon in the bottom-left footer) and click **One-click setup** next to your agent (**Antigravity**, **Cursor**, **Claude Code**, or **Codex**).

Once connected, you can simply tell your AI Agent:

- *"Add this project to Loyado and start it"*
- *"Start the admin app in Loyado as `admin.localhost`"*
- *"Check the latest error logs for `api` in Loyado"*

### Exposed MCP Tools (`loyado --mcp`)

| Tool | Description |
| :--- | :--- |
| `loyado_add_app` | Zero-config add (or update by `cwd`) and start immediately. Only `cwd` is required; name, slug, script, and package manager are auto-detected. |
| `loyado_list_apps` | List all managed apps, running states, `*.localhost` URLs, ports, and paths. |
| `loyado_inspect_project` | Preview detected `package.json` scripts, framework, package manager, and suggested slug. |
| `loyado_update_app` | Update an existing app's slug, script, port mode, extra args, or env vars. |
| `loyado_remove_app` | Stop and remove an app by slug or ID (does not delete local files). |
| `loyado_start_app` | Start an app and return its live `*.localhost` URL and detected port. |
| `loyado_stop_app` | Gracefully stop a running app and its process group. |
| `loyado_restart_app` | Restart an app cleanly. |
| `loyado_get_logs` | Read recent ANSI-stripped stdout/stderr logs for diagnostics. |

MCP Resource: `loyado://apps` (live JSON snapshot of all apps).

### Manual MCP JSON Configuration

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

### Standalone CLI & Agent Skill

The bundled [Agent Skill](./agent-skill/loyado/SKILL.md) also works with the built-in JSON CLI:

```bash
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli add /path/to/project
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli list
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli logs my-app --tail 80
```

---

## Configuration & System Files

| Purpose | Path |
| :--- | :--- |
| App & preferences store | `~/Library/Application Support/dev.loyado.manager/config.json` |
| Runtime control token (`0600`) | `~/Library/Application Support/dev.loyado.manager/control.json` |
| Optional macOS `pf` anchor | `/etc/pf.anchors/com.loyado.proxy` |
| Optional boot LaunchDaemon | `/Library/LaunchDaemons/com.loyado.pf.plist` |

All optional port-80 `pf` files can be removed cleanly via **Preferences → General & Routing → Uninstall rules**.

---

## Tech Stack

- **Desktop & Backend**: [Tauri v2](https://v2.tauri.app), Rust, Tokio, Hyper v1
- **Frontend**: React 19, TypeScript, Vite 6, Tailwind CSS v4, Lucide Icons

---

## License

Released under the [MIT License](./LICENSE).
