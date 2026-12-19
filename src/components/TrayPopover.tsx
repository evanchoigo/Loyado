import { useCallback, useEffect, useState } from "react";
import {
  AppWindow,
  ChevronRight,
  ExternalLink,
  Loader2,
  Power,
} from "lucide-react";
import { resolveLocale, translate } from "../i18n";
import { api } from "../lib/api";
import type { AppConfig, AppRuntime, LanguageCode, ThemeMode } from "../types";

function applyTheme(mode: ThemeMode) {
  const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  const resolved = mode === "system" ? (prefersDark ? "dark" : "light") : mode;
  document.documentElement.dataset.theme = resolved;
}

export function TrayPopover() {
  const [apps, setApps] = useState<AppConfig[]>([]);
  const [runtimes, setRuntimes] = useState<Record<string, AppRuntime>>({});
  const [theme, setTheme] = useState<ThemeMode>("system");
  const [language, setLanguage] = useState<LanguageCode>("auto");
  const [busyIds, setBusyIds] = useState<Set<string>>(new Set());

  const locale = resolveLocale(language);
  const t = (
    key: Parameters<typeof translate>[1],
    vars?: Record<string, string | number>
  ) => translate(locale, key, vars);

  const refresh = useCallback(() => {
    api
      .getSnapshot()
      .then((snap) => {
        setApps(snap.apps);
        setRuntimes(snap.runtimes);
        setTheme(snap.settings.theme);
        setLanguage(snap.settings.language ?? "auto");
      })
      .catch(() => {});
  }, []);

  useEffect(() => {
    applyTheme(theme);
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = () => applyTheme(theme);
    mq.addEventListener("change", listener);
    return () => mq.removeEventListener("change", listener);
  }, [theme]);

  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  useEffect(() => {
    refresh();
    let unlistenTray: (() => void) | undefined;
    let unlistenApps: (() => void) | undefined;
    let unlistenRt: (() => void) | undefined;
    let unlistenSettings: (() => void) | undefined;

    api.onTrayRefresh(() => refresh()).then((fn) => {
      unlistenTray = fn;
    });
    api.onAppsChanged(() => refresh()).then((fn) => {
      unlistenApps = fn;
    });
    api.onRuntimeChanged((rt) => {
      setRuntimes((prev) => ({ ...prev, [rt.appId]: rt }));
    }).then((fn) => {
      unlistenRt = fn;
    });
    api.onSettingsChanged((next) => {
      setTheme(next.theme);
      setLanguage(next.language ?? "auto");
    }).then((fn) => {
      unlistenSettings = fn;
    });

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        api.hideTrayPopover();
      }
    };
    window.addEventListener("keydown", onKeyDown);

    return () => {
      unlistenTray?.();
      unlistenApps?.();
      unlistenRt?.();
      unlistenSettings?.();
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [refresh]);

  const runningCount = apps.filter((a) => {
    const st = runtimes[a.id]?.status;
    return st === "running" || st === "starting";
  }).length;

  const handleToggle = async (app: AppConfig) => {
    const st = runtimes[app.id]?.status;
    const isActive = st === "running" || st === "starting";
    setBusyIds((prev) => new Set(prev).add(app.id));
    try {
      const rt = isActive
        ? await api.stopApp(app.id)
        : await api.startApp(app.id);
      setRuntimes((prev) => ({ ...prev, [app.id]: rt }));
    } catch {
      // ignore in tray quick action
    } finally {
      setBusyIds((prev) => {
        const next = new Set(prev);
        next.delete(app.id);
        return next;
      });
    }
  };

  return (
    <div
      className="flex h-full w-full flex-col overflow-hidden rounded-[12px] border"
      style={{
        backgroundColor: "var(--bg-popover)",
        borderColor: "var(--border-strong)",
        color: "var(--text-primary)",
      }}
    >
      {/* Compact Header */}
      <div
        className="flex h-[34px] shrink-0 items-center justify-between border-b px-3"
        style={{ borderColor: "var(--border-subtle)" }}
      >
        <div className="flex items-center gap-1.5">
          <svg
            width="14"
            height="14"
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
          <span className="text-[12.5px] font-semibold tracking-[-0.02em]">
            Loyado
          </span>
        </div>
        <span
          className="tabular-nums text-[11.5px]"
          style={{ color: "var(--text-muted)" }}
        >
          {t("tray.runningCount", { running: runningCount, total: apps.length })}
        </span>
      </div>

      {/* Compact App list */}
      <div className="min-h-0 flex-1 overflow-y-auto px-1.5 py-1">
        {apps.length === 0 ? (
          <div
            className="flex h-full items-center justify-center px-2 py-3 text-center text-[12px]"
            style={{ color: "var(--text-muted)" }}
          >
            {t("tray.noApps")}
          </div>
        ) : (
          <div className="flex flex-col gap-[1px]">
            {apps.map((app) => {
              const status = runtimes[app.id]?.status ?? "stopped";
              const isActive = status === "running" || status === "starting";
              const isLoading = busyIds.has(app.id) || status === "starting";

              const dotColor =
                status === "running"
                  ? "var(--status-running)"
                  : status === "starting"
                  ? "var(--status-starting)"
                  : status === "error"
                  ? "var(--status-error)"
                  : "var(--status-stopped)";

              const switchBg =
                status === "running"
                  ? "var(--status-running)"
                  : status === "starting"
                  ? "var(--status-starting)"
                  : "var(--border-strong)";

              return (
                <div
                  key={app.id}
                  className="flex h-[30px] items-center justify-between gap-1.5 px-0.5"
                >
                  {/* Left interactive zone: open app detail in main window */}
                  <button
                    type="button"
                    onClick={() => api.showMainWindow(app.id)}
                    title={t("tray.openDetailTip")}
                    className="group/detail flex h-[26px] min-w-0 flex-1 cursor-pointer items-center justify-between gap-1.5 rounded-[6px] border-0 bg-transparent px-1.5 text-left"
                    style={{
                      transition: "background-color 140ms var(--ease-out)",
                    }}
                    onMouseEnter={(e) => {
                      e.currentTarget.style.backgroundColor = "var(--bg-hover)";
                    }}
                    onMouseLeave={(e) => {
                      e.currentTarget.style.backgroundColor = "transparent";
                    }}
                  >
                    <span className="flex min-w-0 items-center gap-2">
                      <span
                        className="h-1.5 w-1.5 shrink-0 rounded-full"
                        style={{
                          backgroundColor: dotColor,
                          opacity: status === "stopped" ? 0.5 : 1,
                        }}
                      />
                      <span
                        className="truncate text-[12.5px] font-medium"
                        style={{ color: "var(--text-primary)" }}
                      >
                        {app.name}
                      </span>
                    </span>
                    <ChevronRight
                      size={13}
                      className="shrink-0 opacity-0 group-hover/detail:translate-x-[1px] group-hover/detail:opacity-75"
                      style={{
                        color: "var(--text-muted)",
                        transition:
                          "opacity 140ms var(--ease-out), transform 140ms var(--ease-out)",
                      }}
                    />
                  </button>

                  {/* Right interactive zone: open browser + compact Toggle Switch */}
                  <div className="flex shrink-0 items-center gap-1 pr-1">
                    {status === "running" && (
                      <button
                        type="button"
                        title={t("tray.openBrowserTip")}
                        onClick={() => {
                          api.openAppBrowser(app.slug).catch(() => {});
                          api.hideTrayPopover();
                        }}
                        className="loyado-btn-ghost flex h-6 w-6 cursor-pointer items-center justify-center rounded-[5px] border-0"
                      >
                        <ExternalLink size={12} />
                      </button>
                    )}

                    <button
                      type="button"
                      role="switch"
                      aria-checked={isActive}
                      aria-label={
                        isActive ? t("tray.stopTip") : t("tray.startTip")
                      }
                      disabled={busyIds.has(app.id)}
                      title={isActive ? t("tray.stopTip") : t("tray.startTip")}
                      onClick={() => handleToggle(app)}
                      className="relative flex h-[16px] w-[28px] shrink-0 cursor-pointer items-center rounded-full border-0 p-[2px] disabled:cursor-not-allowed disabled:opacity-70"
                      style={{
                        backgroundColor: switchBg,
                        transition: "background-color 160ms var(--ease-out)",
                      }}
                    >
                      <span
                        className="flex h-[12px] w-[12px] items-center justify-center rounded-full bg-white shadow-sm"
                        style={{
                          transform: isActive
                            ? "translateX(12px)"
                            : "translateX(0)",
                          transition: "transform 160ms var(--ease-out)",
                        }}
                      >
                        {isLoading && (
                          <Loader2
                            size={8}
                            className="animate-spin"
                            style={{ color: "var(--text-muted)" }}
                          />
                        )}
                      </span>
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Compact Footer */}
      <div
        className="flex h-[34px] shrink-0 items-center justify-between border-t px-1.5"
        style={{
          backgroundColor: "var(--bg-popover-footer)",
          borderColor: "var(--border-subtle)",
        }}
      >
        <button
          type="button"
          onClick={() => api.showMainWindow()}
          className="loyado-btn-ghost flex h-6 cursor-pointer items-center gap-1 rounded-[5px] border-0 px-2 text-[12px] font-medium"
        >
          <AppWindow size={12} />
          <span>{t("tray.openMainWindow")}</span>
        </button>

        <button
          type="button"
          onClick={() => api.quitLoyado()}
          className="loyado-btn-ghost flex h-6 cursor-pointer items-center gap-1 rounded-[5px] border-0 px-2 text-[12px]"
          style={{ color: "var(--text-muted)" }}
        >
          <Power size={12} />
          <span>{t("tray.quit")}</span>
        </button>
      </div>
    </div>
  );
}
