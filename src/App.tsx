import { useCallback, useEffect, useMemo, useState } from "react";
import { api } from "./lib/api";
import { I18nProvider, resolveLocale, translate } from "./i18n";
import type {
  AppConfig,
  AppRuntime,
  AppSettings,
  LogEntry,
  ThemeMode,
} from "./types";
import { Sidebar } from "./components/Sidebar";
import { AppWorkspace } from "./components/AppWorkspace";
import { EmptyState } from "./components/EmptyState";
import { AppFormModal } from "./components/AppFormModal";
import { SettingsModal, type SettingsTab } from "./components/SettingsModal";

const MAX_CLIENT_LOGS = 2000;

function applyTheme(mode: ThemeMode) {
  const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  const resolved = mode === "system" ? (prefersDark ? "dark" : "light") : mode;
  document.documentElement.dataset.theme = resolved;
}

export default function App() {
  const [apps, setApps] = useState<AppConfig[]>([]);
  const [runtimes, setRuntimes] = useState<Record<string, AppRuntime>>({});
  const [logsByApp, setLogsByApp] = useState<Record<string, LogEntry[]>>({});
  const [settings, setSettings] = useState<AppSettings>({
    proxyPort: 18080,
    preferredEditor: "auto",
    preferredTerminal: "Terminal",
    theme: "system",
    language: "auto",
  });
  const [proxyBoundPort, setProxyBoundPort] = useState(18080);
  const [port80Enabled, setPort80Enabled] = useState(false);

  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [busyIds, setBusyIds] = useState<Set<string>>(new Set());
  const [loading, setLoading] = useState(true);

  const [formModalOpen, setFormModalOpen] = useState(false);
  const [editingApp, setEditingApp] = useState<AppConfig | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsTab, setSettingsTab] = useState<SettingsTab>("general");
  const [toast, setToast] = useState<{ text: string; isError?: boolean } | null>(
    null
  );

  const locale = resolveLocale(settings.language);
  const t = useCallback(
    (key: Parameters<typeof translate>[1], vars?: Record<string, string | number>) =>
      translate(locale, key, vars),
    [locale]
  );

  const showToast = useCallback((text: string, isError = false) => {
    setToast({ text, isError });
  }, []);

  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(null), 3200);
    return () => clearTimeout(timer);
  }, [toast]);

  useEffect(() => {
    applyTheme(settings.theme);
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = () => applyTheme(settings.theme);
    mq.addEventListener("change", listener);
    return () => mq.removeEventListener("change", listener);
  }, [settings.theme]);

  useEffect(() => {
    let active = true;
    api
      .getSnapshot()
      .then((snap) => {
        if (!active) return;
        setApps(snap.apps);
        setRuntimes(snap.runtimes);
        setSettings({
          ...snap.settings,
          language: snap.settings.language ?? "auto",
        });
        setProxyBoundPort(snap.proxyBoundPort);
        setPort80Enabled(snap.port80Enabled);
        setSelectedId((prev) =>
          prev && snap.apps.some((a) => a.id === prev)
            ? prev
            : snap.apps[0]?.id ?? null
        );
      })
      .catch((err) =>
        showToast(
          translate(resolveLocale("auto"), "common.loadFailed", {
            error: String(err),
          }),
          true
        )
      )
      .finally(() => {
        if (active) setLoading(false);
      });

    let unlistenLog: (() => void) | undefined;
    let unlistenRt: (() => void) | undefined;
    let unlistenApps: (() => void) | undefined;
    let unlistenSelect: (() => void) | undefined;
    let unlistenSettings: (() => void) | undefined;

    api.onLog((entry) => {
      setLogsByApp((prev) => {
        const list = prev[entry.appId] ?? [];
        const next =
          list.length >= MAX_CLIENT_LOGS
            ? [...list.slice(list.length - MAX_CLIENT_LOGS + 1), entry]
            : [...list, entry];
        return { ...prev, [entry.appId]: next };
      });
    }).then((fn) => {
      unlistenLog = fn;
    });

    api.onRuntimeChanged((rt) => {
      setRuntimes((prev) => ({ ...prev, [rt.appId]: rt }));
    }).then((fn) => {
      unlistenRt = fn;
    });

    api.onAppsChanged(() => {
      api
        .getSnapshot()
        .then((snap) => {
          if (!active) return;
          setApps(snap.apps);
          setRuntimes(snap.runtimes);
          setPort80Enabled(snap.port80Enabled);
          setSelectedId((prev) =>
            prev && snap.apps.some((a) => a.id === prev)
              ? prev
              : snap.apps[0]?.id ?? null
          );
        })
        .catch(() => {});
    }).then((fn) => {
      unlistenApps = fn;
    });

    api.onSelectApp((id) => {
      setSelectedId(id);
    }).then((fn) => {
      unlistenSelect = fn;
    });

    api.onSettingsChanged((next) => {
      if (active) {
        setSettings({ ...next, language: next.language ?? "auto" });
      }
    }).then((fn) => {
      unlistenSettings = fn;
    });

    return () => {
      active = false;
      unlistenLog?.();
      unlistenRt?.();
      unlistenApps?.();
      unlistenSelect?.();
      unlistenSettings?.();
    };
  }, [showToast]);

  useEffect(() => {
    if (!selectedId) return;
    let cancelled = false;
    api
      .getAppLogs(selectedId)
      .then((entries) => {
        if (!cancelled) {
          setLogsByApp((prev) => ({ ...prev, [selectedId]: entries }));
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [selectedId]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "n") {
        e.preventDefault();
        setEditingApp(null);
        setFormModalOpen(true);
      } else if ((e.metaKey || e.ctrlKey) && e.key === ",") {
        e.preventDefault();
        setSettingsOpen(true);
      } else if (e.key === "Escape") {
        setFormModalOpen(false);
        setSettingsOpen(false);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const selectedApp = useMemo(
    () => apps.find((a) => a.id === selectedId) ?? null,
    [apps, selectedId]
  );

  const withBusy = async (appId: string, fn: () => Promise<void>) => {
    setBusyIds((prev) => new Set(prev).add(appId));
    try {
      await fn();
    } catch (err) {
      showToast(String(err), true);
    } finally {
      setBusyIds((prev) => {
        const next = new Set(prev);
        next.delete(appId);
        return next;
      });
    }
  };

  const handleStart = (app: AppConfig) =>
    withBusy(app.id, async () => {
      const rt = await api.startApp(app.id);
      setRuntimes((prev) => ({ ...prev, [app.id]: rt }));
    });

  const handleStop = (app: AppConfig) =>
    withBusy(app.id, async () => {
      const rt = await api.stopApp(app.id);
      setRuntimes((prev) => ({ ...prev, [app.id]: rt }));
    });

  const handleRestart = (app: AppConfig) =>
    withBusy(app.id, async () => {
      const rt = await api.restartApp(app.id);
      setRuntimes((prev) => ({ ...prev, [app.id]: rt }));
    });

  const handleToggleRun = (app: AppConfig) => {
    const st = runtimes[app.id]?.status;
    if (st === "running" || st === "starting") {
      handleStop(app);
    } else {
      handleStart(app);
    }
  };

  const handleDelete = async (app: AppConfig) => {
    const ok = window.confirm(t("common.confirmDelete", { name: app.name }));
    if (!ok) return;
    await withBusy(app.id, async () => {
      await api.deleteApp(app.id);
      setApps((prev) => {
        const next = prev.filter((a) => a.id !== app.id);
        setSelectedId((curr) =>
          curr === app.id ? next[0]?.id ?? null : curr
        );
        return next;
      });
      showToast(t("common.appRemoved", { name: app.name }));
    });
  };

  const handleSavedApp = (saved: AppConfig) => {
    setApps((prev) => {
      const exists = prev.some((a) => a.id === saved.id);
      return exists
        ? prev.map((a) => (a.id === saved.id ? saved : a))
        : [...prev, saved];
    });
    setSelectedId(saved.id);
    setFormModalOpen(false);
    setEditingApp(null);
    showToast(t("common.appSaved", { name: saved.name }));
  };

  const handleClearLogs = async (appId: string) => {
    await api.clearAppLogs(appId);
    setLogsByApp((prev) => ({ ...prev, [appId]: [] }));
  };

  return (
    <I18nProvider language={settings.language}>
      {loading ? (
        <div
          className="flex h-full items-center justify-center text-[13px]"
          style={{ color: "var(--text-muted)" }}
        >
          {t("common.loading")}
        </div>
      ) : (
        <div className="flex h-full w-full overflow-hidden">
          <Sidebar
            apps={apps}
            runtimes={runtimes}
            selectedId={selectedId}
            search={search}
            port80Enabled={port80Enabled}
            proxyBoundPort={proxyBoundPort}
            busyIds={busyIds}
            onSearchChange={setSearch}
            onSelect={setSelectedId}
            onToggleRun={handleToggleRun}
            onAddApp={() => {
              setEditingApp(null);
              setFormModalOpen(true);
            }}
            onOpenSettings={() => {
              setSettingsTab("general");
              setSettingsOpen(true);
            }}
            onOpenAgentSettings={() => {
              setSettingsTab("agent");
              setSettingsOpen(true);
            }}
          />

          {selectedApp ? (
            <AppWorkspace
              app={selectedApp}
              runtime={runtimes[selectedApp.id]}
              logs={logsByApp[selectedApp.id] ?? []}
              port80Enabled={port80Enabled}
              proxyBoundPort={proxyBoundPort}
              busy={busyIds.has(selectedApp.id)}
              onStart={() => handleStart(selectedApp)}
              onStop={() => handleStop(selectedApp)}
              onRestart={() => handleRestart(selectedApp)}
              onEdit={() => {
                setEditingApp(selectedApp);
                setFormModalOpen(true);
              }}
              onDelete={() => handleDelete(selectedApp)}
              onClearLogs={() => handleClearLogs(selectedApp.id)}
              onOpenBrowser={() =>
                api
                  .openAppBrowser(selectedApp.slug)
                  .catch((e) => showToast(String(e), true))
              }
              onOpenFinder={() =>
                api
                  .openProjectFinder(selectedApp.cwd)
                  .catch((e) => showToast(String(e), true))
              }
              onOpenTerminal={() =>
                api
                  .openProjectTerminal(selectedApp.cwd)
                  .catch((e) => showToast(String(e), true))
              }
              onOpenEditor={() =>
                api
                  .openProjectEditor(selectedApp.cwd)
                  .catch((e) => showToast(String(e), true))
              }
            />
          ) : (
            <EmptyState
              onAddApp={() => {
                setEditingApp(null);
                setFormModalOpen(true);
              }}
            />
          )}

          {formModalOpen && (
            <AppFormModal
              editingApp={editingApp}
              port80Enabled={port80Enabled}
              proxyBoundPort={proxyBoundPort}
              onClose={() => {
                setFormModalOpen(false);
                setEditingApp(null);
              }}
              onSaved={handleSavedApp}
            />
          )}

          {settingsOpen && (
            <SettingsModal
              settings={settings}
              initialTab={settingsTab}
              onClose={() => setSettingsOpen(false)}
              onSettingsUpdated={(next) => {
                setSettings(next);
                showToast(
                  translate(resolveLocale(next.language), "common.settingsSaved")
                );
              }}
              onPort80Changed={(enabled) => setPort80Enabled(enabled)}
            />
          )}

          {toast && (
            <div
              className="fixed right-5 bottom-5 z-50 rounded-[10px] border px-3.5 py-2 text-[13px] shadow-lg"
              style={{
                backgroundColor: "var(--bg-surface)",
                borderColor: toast.isError
                  ? "var(--danger)"
                  : "var(--border-strong)",
                color: toast.isError ? "var(--danger)" : "var(--text-primary)",
              }}
            >
              {toast.text}
            </div>
          )}
        </div>
      )}
    </I18nProvider>
  );
}
