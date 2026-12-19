import {
  Bot,
  Play,
  Plus,
  Search,
  Settings,
  ShieldCheck,
  ShieldAlert,
  Square,
  Loader2,
  X,
} from "lucide-react";
import { useI18n } from "../i18n";
import type { AppConfig, AppRuntime } from "../types";

interface SidebarProps {
  apps: AppConfig[];
  runtimes: Record<string, AppRuntime>;
  selectedId: string | null;
  search: string;
  port80Enabled: boolean;
  proxyBoundPort: number;
  busyIds: Set<string>;
  onSearchChange: (value: string) => void;
  onSelect: (id: string) => void;
  onToggleRun: (app: AppConfig) => void;
  onAddApp: () => void;
  onOpenSettings: () => void;
  onOpenAgentSettings: () => void;
}

export function Sidebar({
  apps,
  runtimes,
  selectedId,
  search,
  port80Enabled,
  proxyBoundPort,
  busyIds,
  onSearchChange,
  onSelect,
  onToggleRun,
  onAddApp,
  onOpenSettings,
  onOpenAgentSettings,
}: SidebarProps) {
  const { t } = useI18n();
  const q = search.trim().toLowerCase();
  const filtered = q
    ? apps.filter(
        (a) =>
          a.name.toLowerCase().includes(q) ||
          a.slug.toLowerCase().includes(q) ||
          (a.framework ?? "").toLowerCase().includes(q)
      )
    : apps;

  const runningCount = apps.filter((a) => {
    const st = runtimes[a.id]?.status;
    return st === "running" || st === "starting";
  }).length;

  return (
    <aside
      className="flex h-full w-[276px] shrink-0 flex-col border-r"
      style={{
        backgroundColor: "var(--bg-sidebar)",
        borderColor: "var(--border-subtle)",
      }}
    >
      {/* Dedicated macOS traffic-light drag bar */}
      <div data-tauri-drag-region className="h-[34px] shrink-0" />

      {/* Brand + quick add row aligned cleanly with sidebar content */}
      <div
        data-tauri-drag-region
        className="flex shrink-0 items-center justify-between px-3.5 pb-2.5"
      >
        <div data-tauri-drag-region className="flex items-center gap-2">
          <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            aria-hidden="true"
            className="shrink-0"
          >
            <rect
              x="3"
              y="4.5"
              width="12.5"
              height="3.2"
              rx="1.6"
              fill="currentColor"
            />
            <circle cx="19" cy="6.1" r="2.1" fill="var(--status-running)" />
            <rect
              x="6"
              y="10.4"
              width="15"
              height="3.2"
              rx="1.6"
              fill="currentColor"
              opacity="0.72"
            />
            <rect
              x="4"
              y="16.3"
              width="16"
              height="3.2"
              rx="1.6"
              fill="currentColor"
              opacity="0.48"
            />
          </svg>
          <span className="text-[15px] font-semibold tracking-[-0.02em]">
            Loyado
          </span>
          <span
            className="tabular-nums text-[12px]"
            style={{ color: "var(--text-muted)" }}
          >
            {runningCount}/{apps.length}
          </span>
        </div>
        <button
          type="button"
          onClick={onAddApp}
          title={t("sidebar.addAppTitle")}
          className="loyado-btn-ghost flex h-7 w-7 cursor-pointer items-center justify-center rounded-[7px] border-0"
        >
          <Plus size={16} strokeWidth={2} />
        </button>
      </div>

      {/* Search bar */}
      <div className="px-3 pb-2.5">
        <div className="relative">
          <Search
            size={14}
            className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2"
            style={{ color: "var(--text-muted)" }}
          />
          <input
            type="text"
            value={search}
            onChange={(e) => onSearchChange(e.target.value)}
            placeholder={t("sidebar.searchPlaceholder")}
            className="loyado-input pr-7 pl-8 text-[13px]"
            style={{ height: 31 }}
          />
          {search && (
            <button
              type="button"
              onClick={() => onSearchChange("")}
              className="absolute top-1/2 right-2 -translate-y-1/2 cursor-pointer border-0 bg-transparent p-0.5"
              style={{ color: "var(--text-muted)" }}
              title={t("sidebar.clearFilter")}
            >
              <X size={13} />
            </button>
          )}
        </div>
      </div>

      {/* App list */}
      <div className="flex-1 overflow-y-auto px-2 pb-2">
        {filtered.length === 0 ? (
          <div
            className="px-3 py-8 text-center text-[13px]"
            style={{ color: "var(--text-muted)" }}
          >
            {apps.length === 0 ? t("sidebar.noApps") : t("sidebar.noMatch")}
          </div>
        ) : (
          <div className="flex flex-col gap-0.5">
            {filtered.map((app) => {
              const rt = runtimes[app.id];
              const status = rt?.status ?? "stopped";
              const isActive = status === "running" || status === "starting";
              const isSelected = app.id === selectedId;
              const isBusy = busyIds.has(app.id);

              const dotColor =
                status === "running"
                  ? "var(--status-running)"
                  : status === "starting"
                  ? "var(--status-starting)"
                  : status === "error"
                  ? "var(--status-error)"
                  : "var(--status-stopped)";

              return (
                <div
                  key={app.id}
                  onClick={() => onSelect(app.id)}
                  role="button"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      onSelect(app.id);
                    }
                  }}
                  className="group flex h-[38px] cursor-pointer items-center justify-between gap-2 rounded-[8px] px-2.5"
                  style={{
                    backgroundColor: isSelected
                      ? "var(--bg-selected)"
                      : "transparent",
                    transition: "background-color 140ms var(--ease-out)",
                  }}
                >
                  <div className="flex min-w-0 items-center gap-2.5">
                    <span
                      className="h-2 w-2 shrink-0 rounded-full"
                      style={{
                        backgroundColor: dotColor,
                        opacity: status === "stopped" ? 0.5 : 1,
                      }}
                    />
                    <span
                      className="truncate text-[13.5px] font-medium"
                      style={{ color: "var(--text-primary)" }}
                    >
                      {app.name}
                    </span>
                  </div>

                  <button
                    type="button"
                    disabled={isBusy}
                    onClick={(e) => {
                      e.stopPropagation();
                      onToggleRun(app);
                    }}
                    title={
                      isActive
                        ? t("sidebar.stopService")
                        : t("sidebar.startService")
                    }
                    className={`flex h-7 w-7 shrink-0 cursor-pointer items-center justify-center rounded-[7px] border-0 ${
                      isActive
                        ? "opacity-100"
                        : "opacity-0 group-hover:opacity-100 focus:opacity-100"
                    }`}
                    style={{
                      backgroundColor: isActive
                        ? "var(--bg-surface)"
                        : "transparent",
                      color: isActive ? "var(--danger)" : "var(--accent)",
                      transition:
                        "opacity 140ms var(--ease-out), background-color 140ms var(--ease-out)",
                    }}
                  >
                    {isBusy || status === "starting" ? (
                      <Loader2 size={14} className="animate-spin" />
                    ) : isActive ? (
                      <Square size={12} fill="currentColor" />
                    ) : (
                      <Play size={13} fill="currentColor" />
                    )}
                  </button>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Footer: Port 80 gateway indicator + Agent + Settings */}
      <div
        className="flex shrink-0 items-center justify-between gap-2 border-t px-3 py-2.5"
        style={{ borderColor: "var(--border-subtle)" }}
      >
        <button
          type="button"
          onClick={onOpenSettings}
          className="flex min-w-0 cursor-pointer items-center gap-2 rounded-[7px] border-0 bg-transparent px-1.5 py-1 text-left"
          title={
            port80Enabled
              ? t("sidebar.port80EnabledTip")
              : t("sidebar.port80DisabledTip", { port: proxyBoundPort })
          }
        >
          {port80Enabled ? (
            <ShieldCheck
              size={15}
              className="shrink-0"
              style={{ color: "var(--status-running)" }}
            />
          ) : (
            <ShieldAlert
              size={15}
              className="shrink-0"
              style={{ color: "var(--status-starting)" }}
            />
          )}
          <div className="min-w-0">
            <div
              className="truncate text-[12.5px] font-medium"
              style={{ color: "var(--text-primary)" }}
            >
              {port80Enabled
                ? t("sidebar.port80Enabled")
                : t("sidebar.port80Setup")}
            </div>
            <div
              className="font-mono-code truncate text-[12px]"
              style={{ color: "var(--text-muted)" }}
            >
              {port80Enabled
                ? `80 → :${proxyBoundPort}`
                : t("sidebar.gatewayPort", { port: proxyBoundPort })}
            </div>
          </div>
        </button>

        <div className="flex shrink-0 items-center gap-0.5">
          <button
            type="button"
            onClick={onOpenAgentSettings}
            title={t("sidebar.agentTitle")}
            className="loyado-btn-ghost flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-[7px] border-0"
          >
            <Bot size={15} />
          </button>
          <button
            type="button"
            onClick={onOpenSettings}
            title={t("sidebar.settingsTitle")}
            className="loyado-btn-ghost flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-[7px] border-0"
          >
            <Settings size={15} />
          </button>
        </div>
      </div>
    </aside>
  );
}
