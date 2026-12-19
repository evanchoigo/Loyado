import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { disable as disableAutostart, enable as enableAutostart, isEnabled as isAutostartEnabled } from "@tauri-apps/plugin-autostart";
import type {
  AgentIntegrationSummary,
  AppConfig,
  AppInput,
  AppRuntime,
  AppSettings,
  AppSnapshot,
  DetectedProject,
  EditorOption,
  LogEntry,
  Port80Status,
} from "../types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const mockLogListeners = new Set<(entry: LogEntry) => void>();
let mockNextLogId = 100;

function getPreviewOverrides(): {
  lang?: AppSettings["language"];
  theme?: AppSettings["theme"];
} {
  if (typeof window === "undefined") return {};
  const sp = new URLSearchParams(window.location.search);
  const lang = sp.get("lang") as AppSettings["language"] | null;
  const theme = sp.get("theme") as AppSettings["theme"] | null;
  return {
    lang: lang ?? undefined,
    theme: theme ?? undefined,
  };
}

export const api = {
  async getSnapshot(): Promise<AppSnapshot> {
    if (!isTauriRuntime()) {
      const ov = getPreviewOverrides();
      return {
        ...mockSnapshot,
        settings: {
          ...mockSnapshot.settings,
          ...(ov.lang ? { language: ov.lang } : {}),
          ...(ov.theme ? { theme: ov.theme } : {}),
        },
      };
    }
    return invoke<AppSnapshot>("get_snapshot");
  },

  async pickFolder(): Promise<string | null> {
    if (!isTauriRuntime()) return "/Users/demo/Projects/loyado-demo";
    const selected = await open({
      directory: true,
      multiple: false,
      title: "选择 Node.js 项目目录",
    });
    return typeof selected === "string" ? selected : null;
  },

  async inspectProject(dir: string): Promise<DetectedProject> {
    if (!isTauriRuntime()) {
      return {
        cwd: dir,
        name: "loyado-demo",
        suggestedSlug: "loyado-demo",
        hasPackageJson: true,
        packageManager: "pnpm",
        framework: "Vite",
        scripts: [
          { name: "dev", command: "vite" },
          { name: "build", command: "vite build" },
          { name: "preview", command: "vite preview" },
        ],
        recommendedScript: "dev",
      };
    }
    return invoke<DetectedProject>("inspect_project", { dir });
  },

  async upsertApp(input: AppInput): Promise<AppConfig> {
    if (!isTauriRuntime()) {
      const now = Date.now();
      return {
        ...input,
        id: input.id ?? `mock-${now}`,
        createdAt: now,
        updatedAt: now,
      };
    }
    return invoke<AppConfig>("upsert_app", { input });
  },

  async deleteApp(appId: string): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke<void>("delete_app", { appId });
  },

  async startApp(appId: string): Promise<AppRuntime> {
    if (!isTauriRuntime()) {
      const port = appId === "demo-2" ? 41002 : appId === "demo-3" ? 4000 : 41000;
      const now = Date.now();
      const newLogs: LogEntry[] =
        appId === "demo-2"
          ? [
              {
                id: mockNextLogId++,
                appId,
                timestamp: now - 500,
                stream: "system",
                text: `▸ bun run dev  (dir: /Users/dev/Projects/docs-portal, port: ${port})`,
              },
              {
                id: mockNextLogId++,
                appId,
                timestamp: now - 300,
                stream: "stdout",
                text: "\x1b[1m  ▲ Next.js 15.2.0\x1b[22m (Turbopack)",
              },
              {
                id: mockNextLogId++,
                appId,
                timestamp: now - 150,
                stream: "stdout",
                text: `  - Local:        \x1b[36mhttp://localhost:${port}\x1b[39m`,
              },
              {
                id: mockNextLogId++,
                appId,
                timestamp: now,
                stream: "stdout",
                text: "  \x1b[32m✓ Ready in 482ms\x1b[39m",
              },
            ]
          : [];
      if (newLogs.length > 0) {
        mockLogs[appId] = [...(mockLogs[appId] ?? []), ...newLogs];
        for (const entry of newLogs) {
          mockLogListeners.forEach((cb) => cb(entry));
        }
      }
      const rt: AppRuntime = {
        appId,
        status: "running",
        pid: 48291,
        assignedPort: port,
        detectedPort: port,
        activePort: port,
        startedAt: now,
        exitCode: null,
        lastError: null,
      };
      mockSnapshot.runtimes[appId] = rt;
      return rt;
    }
    return invoke<AppRuntime>("start_app", { appId });
  },

  async stopApp(appId: string): Promise<AppRuntime> {
    if (!isTauriRuntime()) {
      const rt: AppRuntime = {
        appId,
        status: "stopped",
        pid: null,
        assignedPort: null,
        detectedPort: null,
        activePort: null,
        startedAt: null,
        exitCode: 0,
        lastError: null,
      };
      mockSnapshot.runtimes[appId] = rt;
      return rt;
    }
    return invoke<AppRuntime>("stop_app", { appId });
  },

  async restartApp(appId: string): Promise<AppRuntime> {
    if (!isTauriRuntime()) return this.startApp(appId);
    return invoke<AppRuntime>("restart_app", { appId });
  },

  async getAppLogs(appId: string): Promise<LogEntry[]> {
    if (!isTauriRuntime()) return mockLogs[appId] ?? [];
    return invoke<LogEntry[]>("get_app_logs", { appId });
  },

  async clearAppLogs(appId: string): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke<void>("clear_app_logs", { appId });
  },

  async updateSettings(settings: AppSettings): Promise<AppSettings> {
    if (!isTauriRuntime()) return settings;
    return invoke<AppSettings>("update_settings", { settings });
  },

  async getPort80Status(): Promise<Port80Status> {
    if (!isTauriRuntime()) {
      return {
        enabled: true,
        anchorInstalled: true,
        pfConfConfigured: true,
        launchDaemonInstalled: true,
        proxyPort: 18080,
        activeRules:
          "rdr pass on lo0 inet proto tcp from any to 127.0.0.1 port 80 -> 127.0.0.1 port 18080",
        installScript: "# macOS pf install script",
        uninstallScript: "# macOS pf uninstall script",
      };
    }
    return invoke<Port80Status>("get_port80_status");
  },

  async enablePort80(): Promise<Port80Status> {
    if (!isTauriRuntime()) return this.getPort80Status();
    return invoke<Port80Status>("enable_port80");
  },

  async disablePort80(): Promise<Port80Status> {
    if (!isTauriRuntime()) return this.getPort80Status();
    return invoke<Port80Status>("disable_port80");
  },

  async getEditors(): Promise<EditorOption[]> {
    if (!isTauriRuntime()) {
      return [
        { id: "antigravity", name: "Antigravity", appName: "Antigravity", installed: true },
        { id: "cursor", name: "Cursor", appName: "Cursor", installed: true },
        { id: "vscode", name: "Visual Studio Code", appName: "Visual Studio Code", installed: true },
      ];
    }
    return invoke<EditorOption[]>("get_editors");
  },

  async getTerminals(): Promise<EditorOption[]> {
    if (!isTauriRuntime()) {
      return [
        { id: "Terminal", name: "Terminal (系统终端)", appName: "Terminal", installed: true },
        { id: "iTerm", name: "iTerm2", appName: "iTerm", installed: false },
      ];
    }
    return invoke<EditorOption[]>("get_terminals");
  },

  async getAutostartEnabled(): Promise<boolean> {
    if (!isTauriRuntime()) return false;
    try {
      return await isAutostartEnabled();
    } catch {
      return false;
    }
  },

  async setAutostartEnabled(enabled: boolean): Promise<boolean> {
    if (!isTauriRuntime()) return enabled;
    if (enabled) {
      await enableAutostart();
    } else {
      await disableAutostart();
    }
    return isAutostartEnabled();
  },

  async openAppBrowser(slug: string): Promise<void> {
    if (!isTauriRuntime()) {
      window.open(`http://${slug}.localhost`, "_blank");
      return;
    }
    return invoke<void>("open_app_browser", { slug });
  },

  async openProjectFinder(cwd: string): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke<void>("open_project_finder", { cwd });
  },

  async openProjectTerminal(cwd: string): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke<void>("open_project_terminal", { cwd });
  },

  async openProjectEditor(cwd: string): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke<void>("open_project_editor", { cwd });
  },

  async onLog(cb: (entry: LogEntry) => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) {
      mockLogListeners.add(cb);
      return () => {
        mockLogListeners.delete(cb);
      };
    }
    return listen<LogEntry>("app-log", (e) => cb(e.payload));
  },

  async onRuntimeChanged(cb: (rt: AppRuntime) => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen<AppRuntime>("app-runtime-changed", (e) => cb(e.payload));
  },

  async onAppsChanged(cb: () => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen("apps-changed", () => cb());
  },

  async onTrayRefresh(cb: () => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen("tray-refresh", () => cb());
  },

  async onSelectApp(cb: (appId: string) => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen<string>("select-app", (e) => cb(e.payload));
  },

  async onSettingsChanged(cb: (settings: AppSettings) => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen<AppSettings>("settings-changed", (e) => cb(e.payload));
  },

  async showMainWindow(appId?: string): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke<void>("show_main_window_cmd", { appId: appId ?? null });
  },

  async hideTrayPopover(): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke<void>("hide_tray_popover_cmd");
  },

  async quitLoyado(): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke<void>("quit_loyado_cmd");
  },

  async getAgentIntegrations(): Promise<AgentIntegrationSummary> {
    if (!isTauriRuntime()) {
      return {
        ...mockAgentSummary,
        targets: mockAgentSummary.targets.map((t) => ({ ...t })),
      };
    }
    return invoke<AgentIntegrationSummary>("get_agent_integrations");
  },

  async installAgent(targetId: string): Promise<AgentIntegrationSummary> {
    if (!isTauriRuntime()) {
      mockAgentSummary.targets = mockAgentSummary.targets.map((t) =>
        t.id === targetId
          ? { ...t, mcpInstalled: Boolean(t.mcpPath), skillInstalled: true }
          : t
      );
      return this.getAgentIntegrations();
    }
    return invoke<AgentIntegrationSummary>("install_agent", { targetId });
  },

  async uninstallAgent(targetId: string): Promise<AgentIntegrationSummary> {
    if (!isTauriRuntime()) {
      mockAgentSummary.targets = mockAgentSummary.targets.map((t) =>
        t.id === targetId
          ? { ...t, mcpInstalled: false, skillInstalled: false }
          : t
      );
      return this.getAgentIntegrations();
    }
    return invoke<AgentIntegrationSummary>("uninstall_agent", { targetId });
  },
};

const mockAgentSummary: AgentIntegrationSummary = {
  binaryPath: "/Applications/Loyado.app/Contents/MacOS/loyado",
  mcpJsonSnippet: JSON.stringify(
    {
      mcpServers: {
        loyado: {
          command: "/Applications/Loyado.app/Contents/MacOS/loyado",
          args: ["--mcp"],
        },
      },
    },
    null,
    2
  ),
  skillMarkdown:
    "---\nname: loyado\ndescription: Register, start, stop, and inspect local web apps in Loyado\n---\n\n# Loyado\nUse `loyado_add_app` with `cwd` for zero-config setup.\n",
  targets: [
    {
      id: "antigravity",
      name: "Antigravity",
      description: "",
      detected: true,
      mcpPath: "~/.gemini/config/mcp_config.json",
      mcpInstalled: true,
      skillPath: "~/.gemini/config/skills/loyado/SKILL.md",
      skillInstalled: true,
    },
    {
      id: "cursor",
      name: "Cursor",
      description: "",
      detected: true,
      mcpPath: "~/.cursor/mcp.json",
      mcpInstalled: false,
      skillPath: "~/.cursor/skills/loyado/SKILL.md",
      skillInstalled: false,
    },
    {
      id: "claude-code",
      name: "Claude Code",
      description: "",
      detected: true,
      mcpPath: "~/.claude.json",
      mcpInstalled: false,
      skillPath: "~/.claude/skills/loyado/SKILL.md",
      skillInstalled: false,
    },
    {
      id: "codex",
      name: "Codex",
      description: "",
      detected: false,
      mcpPath: null,
      mcpInstalled: false,
      skillPath: "~/.codex/skills/loyado/SKILL.md",
      skillInstalled: false,
    },
  ],
};

// Preview mock data used only when inspecting frontend standalone in a browser
const mockSnapshot: AppSnapshot = {
  apps: [
    {
      id: "demo-1",
      name: "Admin Console",
      slug: "admin",
      cwd: "/Users/dev/Projects/admin-console",
      packageManager: "pnpm",
      script: "dev",
      customCommand: null,
      framework: "Vite",
      portMode: "auto",
      fixedPort: null,
      extraArgs: "",
      env: {},
      createdAt: Date.now() - 86400000,
      updatedAt: Date.now() - 3600000,
    },
    {
      id: "demo-2",
      name: "Docs Portal",
      slug: "docs",
      cwd: "/Users/dev/Projects/docs-portal",
      packageManager: "bun",
      script: "dev",
      customCommand: null,
      framework: "Next.js",
      portMode: "auto",
      fixedPort: null,
      extraArgs: "",
      env: {},
      createdAt: Date.now() - 172800000,
      updatedAt: Date.now() - 7200000,
    },
    {
      id: "demo-3",
      name: "Mock API Gateway",
      slug: "api",
      cwd: "/Users/dev/Projects/mock-api",
      packageManager: "npm",
      script: "start",
      customCommand: null,
      framework: "Express",
      portMode: "fixed",
      fixedPort: 4000,
      extraArgs: "",
      env: {},
      createdAt: Date.now() - 259200000,
      updatedAt: Date.now() - 10800000,
    },
  ],
  runtimes: {
    "demo-1": {
      appId: "demo-1",
      status: "running",
      pid: 31204,
      assignedPort: 41000,
      detectedPort: 41000,
      activePort: 41000,
      startedAt: Date.now() - 420000,
      exitCode: null,
      lastError: null,
    },
    "demo-2": {
      appId: "demo-2",
      status: "stopped",
      pid: null,
      assignedPort: null,
      detectedPort: null,
      activePort: null,
      startedAt: null,
      exitCode: 0,
      lastError: null,
    },
    "demo-3": {
      appId: "demo-3",
      status: "running",
      pid: 31890,
      assignedPort: 4000,
      detectedPort: 4000,
      activePort: 4000,
      startedAt: Date.now() - 120000,
      exitCode: null,
      lastError: null,
    },
  },
  settings: {
    proxyPort: 18080,
    preferredEditor: "auto",
    preferredTerminal: "Terminal",
    theme: "system",
    language: "auto",
  },
  proxyBoundPort: 18080,
  port80Enabled: true,
};

const mockLogs: Record<string, LogEntry[]> = {
  "demo-1": [
    {
      id: 1,
      appId: "demo-1",
      timestamp: Date.now() - 420000,
      stream: "system",
      text: "▸ pnpm run dev --port 41000  (dir: /Users/dev/Projects/admin-console, port: 41000)",
    },
    {
      id: 2,
      appId: "demo-1",
      timestamp: Date.now() - 419200,
      stream: "stdout",
      text: "\x1b[32m  VITE v6.3.0\x1b[39m  \x1b[2mready in\x1b[22m \x1b[1m194\x1b[22m ms",
    },
    {
      id: 3,
      appId: "demo-1",
      timestamp: Date.now() - 419100,
      stream: "stdout",
      text: "  \x1b[32m➜\x1b[39m  \x1b[1mLocal:\x1b[22m   \x1b[36mhttp://localhost:\x1b[1m41000\x1b[22m/\x1b[39m",
    },
    {
      id: 4,
      appId: "demo-1",
      timestamp: Date.now() - 410000,
      stream: "stdout",
      text: "\x1b[2m10:24:12\x1b[22m \x1b[36m[vite]\x1b[39m \x1b[32mhmr update\x1b[39m /src/components/Layout.tsx",
    },
    {
      id: 5,
      appId: "demo-1",
      timestamp: Date.now() - 398000,
      stream: "stdout",
      text: "\x1b[2m10:24:24\x1b[22m \x1b[36m[vite]\x1b[39m \x1b[32mhmr update\x1b[39m /src/pages/Dashboard.tsx",
    },
  ],
  "demo-3": [
    {
      id: 20,
      appId: "demo-3",
      timestamp: Date.now() - 120000,
      stream: "system",
      text: "▸ npm run start  (dir: /Users/dev/Projects/mock-api, port: 4000)",
    },
    {
      id: 21,
      appId: "demo-3",
      timestamp: Date.now() - 119200,
      stream: "stdout",
      text: "\x1b[32m[api]\x1b[39m Express mock server listening on \x1b[36mhttp://127.0.0.1:4000\x1b[39m",
    },
    {
      id: 22,
      appId: "demo-3",
      timestamp: Date.now() - 102000,
      stream: "stdout",
      text: "\x1b[32mGET\x1b[39m /v1/projects \x1b[32m200\x1b[39m 11ms",
    },
  ],
};
