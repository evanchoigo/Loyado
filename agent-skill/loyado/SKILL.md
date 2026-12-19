---
name: loyado
description: >-
  Register, start, stop, restart, and inspect local Node.js web apps in Loyado
  with zero-config automatic http://<app-name>.localhost subdomain routing.
  Use when the user asks to add a project to Loyado, host/start a local web app
  with a custom .localhost domain, check running local apps, or inspect app logs.
---

# Loyado Local Web App Manager

Loyado manages local Node.js web apps and automatically routes them to `http://<slug>.localhost` (no port numbers required when macOS port-80 forwarding is enabled).

## Preferred Method: Loyado MCP Tools

When the `loyado` MCP server is connected, use its tools directly:

1. **Zero-config add & start** (most common):
   - Call `loyado_add_app` with `{ "cwd": "<absolute-project-path>", "start": true }`.
   - Only `cwd` is required. Loyado auto-detects `name`, subdomain `slug`, `packageManager` (`pnpm`/`bun`/`yarn`/`npm`), `framework`, and dev `script` from `package.json`, deduplicates conflicting slugs, allocates a free port, and returns the accessible `url`.
   - Pass optional `slug`, `name`, `script`, `fixedPort` + `portMode: "fixed"`, `extraArgs`, or `env` only if the user explicitly requests them.
2. **List apps & check status**:
   - Call `loyado_list_apps` to inspect all registered apps, their running state, URLs, and ports.
3. **Lifecycle control**:
   - Call `loyado_start_app`, `loyado_stop_app`, `loyado_restart_app`, or `loyado_remove_app` with `{ "target": "<slug-or-id>" }`.
4. **Diagnose startup/runtime errors**:
   - Call `loyado_get_logs` with `{ "target": "<slug-or-id>", "tail": 80 }` to read clean ANSI-stripped logs.

## Fallback Method: Loyado CLI

If MCP tools are not connected in the current session, invoke the Loyado binary directly (all commands output JSON):

```bash
# Zero-config add and start current project
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli add /absolute/path/to/project

# Optional flags: --slug <name> --script <dev> --port <3000> --no-start
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli add /absolute/path/to/project --slug my-app

# List / start / stop / restart / logs / remove
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli list
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli start my-app
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli stop my-app
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli restart my-app
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli logs my-app --tail 80
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli remove my-app
```

## Validation

After adding or starting an app, confirm that the returned JSON contains `"ok": true` and report the live `url` (e.g. `http://<slug>.localhost`) and detected port back to the user. If the status is `"error"`, fetch logs via `loyado_get_logs` before reporting the failure.
