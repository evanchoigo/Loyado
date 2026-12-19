import { useState } from "react";
import {
  Check,
  Code2,
  Copy,
  ExternalLink,
  FolderOpen,
  Loader2,
  Pencil,
  Play,
  RotateCw,
  Square,
  Terminal,
  Trash2,
} from "lucide-react";
import { useI18n } from "../i18n";
import type { AppConfig, AppRuntime, LogEntry } from "../types";
import { LogConsole } from "./LogConsole";

interface AppWorkspaceProps {
  app: AppConfig;
  runtime: AppRuntime | undefined;
  logs: LogEntry[];
  port80Enabled: boolean;
  proxyBoundPort: number;
  busy: boolean;
  onStart: () => void;
  onStop: () => void;
  onRestart: () => void;
  onEdit: () => void;
  onDelete: () => void;
  onClearLogs: () => void;
  onOpenBrowser: () => void;
  onOpenFinder: () => void;
  onOpenTerminal: () => void;
  onOpenEditor: () => void;
}

export function AppWorkspace({
  app,
  runtime,
  logs,
  port80Enabled,
  proxyBoundPort,
  busy,
  onStart,
  onStop,
  onRestart,
  onEdit,
  onDelete,
  onClearLogs,
  onOpenBrowser,
  onOpenFinder,
  onOpenTerminal,
  onOpenEditor,
}: AppWorkspaceProps) {
  const { t } = useI18n();
  const [copiedUrl, setCopiedUrl] = useState(false);

  const status = runtime?.status ?? "stopped";
  const isActive = status === "running" || status === "starting";
  const routeUrl = port80Enabled
    ? `http://${app.slug}.localhost`
    : `http://${app.slug}.localhost:${proxyBoundPort}`;

  const statusLabel =
    status === "running"
      ? t("status.running")
      : status === "starting"
      ? t("status.starting")
      : status === "error"
      ? t("status.error")
      : t("status.stopped");

  const statusColor =
    status === "running"
      ? "var(--status-running)"
      : status === "starting"
      ? "var(--status-starting)"
      : status === "error"
      ? "var(--status-error)"
      : "var(--status-stopped)";

  const commandSummary =
    app.packageManager === "custom"
      ? app.customCommand || t("workspace.noCommand")
      : `${app.packageManager} run ${app.script || "dev"}${
          app.extraArgs.trim() ? ` ${app.extraArgs.trim()}` : ""
        }`;

  const activePort = runtime?.activePort ?? runtime?.assignedPort ?? null;

  const handleCopyUrl = async () => {
    try {
      await navigator.clipboard.writeText(routeUrl);
      setCopiedUrl(true);
      setTimeout(() => setCopiedUrl(false), 1500);
    } catch {
      // ignore
    }
  };

  return (
    <main className="flex min-w-0 flex-1 flex-col">
      {/* Top window drag zone aligned with sidebar traffic-light bar */}
      <div
        data-tauri-drag-region
        className="h-[34px] shrink-0"
        style={{ backgroundColor: "var(--bg-window)" }}
      />

      {/* Workspace Header */}
      <header
        className="shrink-0 px-6 pb-4"
        style={{ backgroundColor: "var(--bg-window)" }}
      >

        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2.5">
              <h1 className="m-0 truncate text-[20px] font-semibold tracking-[-0.02em]">
                {app.name}
              </h1>
              <span
                className="inline-flex shrink-0 items-center gap-1.5 text-[13px] font-medium"
                style={{ color: statusColor }}
              >
                <span
                  className="h-2 w-2 rounded-full"
                  style={{ backgroundColor: statusColor }}
                />
                {statusLabel}
              </span>
            </div>

            {/* Route URL + active upstream port */}
            <div className="mt-1.5 flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={onOpenBrowser}
                className="font-mono-code inline-flex cursor-pointer items-center gap-1.5 border-0 bg-transparent p-0 text-[13.5px] font-medium hover:underline"
                style={{ color: "var(--accent)" }}
                title={t("workspace.openInBrowser")}
              >
                <span>{routeUrl}</span>
                <ExternalLink size={13} />
              </button>

              <button
                type="button"
                onClick={handleCopyUrl}
                className="loyado-btn-ghost flex h-6 w-6 cursor-pointer items-center justify-center rounded-[5px] border-0"
                title={t("workspace.copyUrl")}
              >
                {copiedUrl ? <Check size={12} /> : <Copy size={12} />}
              </button>

              {activePort && (
                <span
                  className="font-mono-code text-[12.5px]"
                  style={{ color: "var(--text-muted)" }}
                >
                  → 127.0.0.1:{activePort}
                </span>
              )}
            </div>
          </div>

          {/* Primary lifecycle controls */}
          <div className="flex shrink-0 items-center gap-2">
            {isActive ? (
              <>
                <button
                  type="button"
                  disabled={busy}
                  onClick={onRestart}
                  className="loyado-btn"
                >
                  <RotateCw size={14} className={busy ? "animate-spin" : ""} />
                  <span>{t("workspace.restart")}</span>
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={onStop}
                  className="loyado-btn loyado-btn-danger"
                >
                  {busy ? (
                    <Loader2 size={14} className="animate-spin" />
                  ) : (
                    <Square size={12} fill="currentColor" />
                  )}
                  <span>{t("workspace.stop")}</span>
                </button>
              </>
            ) : (
              <button
                type="button"
                disabled={busy}
                onClick={onStart}
                className="loyado-btn loyado-btn-primary"
              >
                {busy ? (
                  <Loader2 size={14} className="animate-spin" />
                ) : (
                  <Play size={13} fill="currentColor" />
                )}
                <span>{t("workspace.startService")}</span>
              </button>
            )}

            <div
              className="mx-0.5 h-5 w-px"
              style={{ backgroundColor: "var(--border-subtle)" }}
            />

            <button
              type="button"
              onClick={onEdit}
              title={t("workspace.editConfig")}
              className="loyado-btn-ghost flex h-8 w-8 cursor-pointer items-center justify-center rounded-[8px] border-0"
            >
              <Pencil size={15} />
            </button>
            <button
              type="button"
              onClick={onDelete}
              title={t("workspace.deleteApp")}
              className="loyado-btn-ghost flex h-8 w-8 cursor-pointer items-center justify-center rounded-[8px] border-0"
              style={{ color: "var(--text-muted)" }}
            >
              <Trash2 size={15} />
            </button>
          </div>
        </div>

        {/* Quick open actions + concise project details */}
        <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-1.5">
            <button
              type="button"
              onClick={onOpenBrowser}
              className="loyado-btn h-[30px] px-2.5 text-[12.5px]"
            >
              <ExternalLink size={13} />
              <span>{t("workspace.actionBrowser")}</span>
            </button>
            <button
              type="button"
              onClick={onOpenEditor}
              className="loyado-btn h-[30px] px-2.5 text-[12.5px]"
            >
              <Code2 size={13} />
              <span>{t("workspace.actionEditor")}</span>
            </button>
            <button
              type="button"
              onClick={onOpenTerminal}
              className="loyado-btn h-[30px] px-2.5 text-[12.5px]"
            >
              <Terminal size={13} />
              <span>{t("workspace.actionTerminal")}</span>
            </button>
            <button
              type="button"
              onClick={onOpenFinder}
              className="loyado-btn h-[30px] px-2.5 text-[12.5px]"
            >
              <FolderOpen size={13} />
              <span>{t("workspace.actionFinder")}</span>
            </button>
          </div>

          <div
            className="flex min-w-0 items-center gap-4 text-[12.5px]"
            style={{ color: "var(--text-muted)" }}
          >
            {app.framework && <span>{app.framework}</span>}
            <span
              className="font-mono-code max-w-[240px] truncate"
              title={commandSummary}
            >
              {commandSummary}
            </span>
            <span className="tabular-nums shrink-0">
              {app.portMode === "fixed" && app.fixedPort
                ? t("workspace.fixedPort", { port: app.fixedPort })
                : t("workspace.autoPort")}
            </span>
          </div>
        </div>

        {/* Working directory path line */}
        <div
          className="font-mono-code selectable mt-2.5 truncate text-[12px]"
          style={{ color: "var(--text-muted)" }}
          title={app.cwd}
        >
          {app.cwd}
        </div>

        {runtime?.lastError && status === "error" && (
          <div
            className="mt-2.5 rounded-[8px] px-3 py-2 text-[13px]"
            style={{
              backgroundColor: "var(--danger-soft)",
              color: "var(--danger)",
            }}
          >
            {runtime.lastError}
          </div>
        )}
      </header>

      {/* Live Console Log */}
      <LogConsole appName={app.name} logs={logs} onClear={onClearLogs} />
    </main>
  );
}
