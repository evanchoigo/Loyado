export type PackageManager = "pnpm" | "npm" | "yarn" | "bun" | "custom";
export type PortMode = "auto" | "fixed";
export type AppStatus = "stopped" | "starting" | "running" | "error";
export type ThemeMode = "system" | "light" | "dark";

export interface AppConfig {
  id: string;
  name: string;
  slug: string;
  cwd: string;
  packageManager: PackageManager;
  script: string | null;
  customCommand: string | null;
  framework: string | null;
  portMode: PortMode;
  fixedPort: number | null;
  extraArgs: string;
  env: Record<string, string>;
  createdAt: number;
  updatedAt: number;
}

export interface AppInput {
  id: string | null;
  name: string;
  slug: string;
  cwd: string;
  packageManager: PackageManager;
  script: string | null;
  customCommand: string | null;
  framework: string | null;
  portMode: PortMode;
  fixedPort: number | null;
  extraArgs: string;
  env: Record<string, string>;
}

export interface AppRuntime {
  appId: string;
  status: AppStatus;
  pid: number | null;
  assignedPort: number | null;
  detectedPort: number | null;
  activePort: number | null;
  startedAt: number | null;
  exitCode: number | null;
  lastError: string | null;
}

export interface LogEntry {
  id: number;
  appId: string;
  timestamp: number;
  stream: "stdout" | "stderr" | "system";
  text: string;
}

export type LanguageCode =
  | "auto"
  | "zh-CN"
  | "zh-TW"
  | "en"
  | "ja"
  | "ko"
  | "es"
  | "fr"
  | "de";

export interface AppSettings {
  proxyPort: number;
  preferredEditor: string;
  preferredTerminal: string;
  theme: ThemeMode;
  language: LanguageCode;
}

export interface DetectedScript {
  name: string;
  command: string;
}

export interface DetectedProject {
  cwd: string;
  name: string;
  suggestedSlug: string;
  hasPackageJson: boolean;
  packageManager: PackageManager;
  framework: string | null;
  scripts: DetectedScript[];
  recommendedScript: string | null;
}

export interface Port80Status {
  enabled: boolean;
  anchorInstalled: boolean;
  pfConfConfigured: boolean;
  launchDaemonInstalled: boolean;
  proxyPort: number;
  activeRules: string;
  installScript: string;
  uninstallScript: string;
}

export interface EditorOption {
  id: string;
  name: string;
  appName: string;
  installed: boolean;
}

export interface AppSnapshot {
  apps: AppConfig[];
  runtimes: Record<string, AppRuntime>;
  settings: AppSettings;
  proxyBoundPort: number;
  port80Enabled: boolean;
}

export interface AgentTargetStatus {
  id: string;
  name: string;
  description: string;
  detected: boolean;
  mcpPath: string | null;
  mcpInstalled: boolean;
  skillPath: string;
  skillInstalled: boolean;
}

export interface AgentIntegrationSummary {
  binaryPath: string;
  mcpJsonSnippet: string;
  skillMarkdown: string;
  targets: AgentTargetStatus[];
}
