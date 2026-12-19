import { useEffect, useState } from "react";
import {
  Check,
  ChevronDown,
  ChevronRight,
  Copy,
  Loader2,
  ShieldAlert,
  ShieldCheck,
  X,
} from "lucide-react";
import {
  resolveLocale,
  SUPPORTED_LANGUAGES,
  translate,
  type TranslationKey,
} from "../i18n";
import { api } from "../lib/api";
import type {
  AgentIntegrationSummary,
  AppSettings,
  EditorOption,
  LanguageCode,
  Port80Status,
  ThemeMode,
} from "../types";

export type SettingsTab = "general" | "agent";

interface SettingsModalProps {
  settings: AppSettings;
  initialTab?: SettingsTab;
  onClose: () => void;
  onSettingsUpdated: (settings: AppSettings) => void;
  onPort80Changed: (enabled: boolean) => void;
}

const AGENT_DESC_KEYS: Record<string, TranslationKey> = {
  antigravity: "agent.desc.antigravity",
  cursor: "agent.desc.cursor",
  "claude-code": "agent.desc.claude-code",
  codex: "agent.desc.codex",
};

export function SettingsModal({
  settings,
  initialTab = "general",
  onClose,
  onSettingsUpdated,
  onPort80Changed,
}: SettingsModalProps) {
  const [activeTab, setActiveTab] = useState<SettingsTab>(initialTab);
  const [draft, setDraft] = useState<AppSettings>({
    ...settings,
    language: settings.language ?? "auto",
  });
  const [port80, setPort80] = useState<Port80Status | null>(null);
  const [port80Busy, setPort80Busy] = useState(false);
  const [showScript, setShowScript] = useState(false);
  const [copiedScript, setCopiedScript] = useState(false);

  const [autostart, setAutostart] = useState(false);
  const [autostartBusy, setAutostartBusy] = useState(false);

  const [editors, setEditors] = useState<EditorOption[]>([]);
  const [terminals, setTerminals] = useState<EditorOption[]>([]);

  const [agentSummary, setAgentSummary] =
    useState<AgentIntegrationSummary | null>(null);
  const [agentBusyId, setAgentBusyId] = useState<string | null>(null);
  const [copiedMcp, setCopiedMcp] = useState(false);
  const [copiedSkill, setCopiedSkill] = useState(false);
  const [showSkillMd, setShowSkillMd] = useState(false);

  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  // Live preview selected language inside modal before saving
  const previewLocale = resolveLocale(draft.language);
  const t = (key: TranslationKey, vars?: Record<string, string | number>) =>
    translate(previewLocale, key, vars);

  useEffect(() => {
    Promise.all([
      api.getPort80Status().catch(() => null),
      api.getEditors().catch(() => []),
      api.getTerminals().catch(() => []),
      api.getAutostartEnabled().catch(() => false),
      api.getAgentIntegrations().catch(() => null),
    ]).then(([p80, eds, terms, auto, agent]) => {
      setPort80(p80);
      setEditors(eds);
      setTerminals(terms);
      setAutostart(auto);
      setAgentSummary(agent);
    });
  }, []);

  const handleEnablePort80 = async () => {
    setError(null);
    setNotice(null);
    setPort80Busy(true);
    try {
      const st = await api.enablePort80();
      setPort80(st);
      onPort80Changed(st.enabled);
      setNotice(
        st.enabled
          ? t("settings.port80EnabledNotice")
          : t("settings.port80WrittenNotice")
      );
    } catch (err) {
      setError(String(err));
    } finally {
      setPort80Busy(false);
    }
  };

  const handleDisablePort80 = async () => {
    setError(null);
    setNotice(null);
    setPort80Busy(true);
    try {
      const st = await api.disablePort80();
      setPort80(st);
      onPort80Changed(st.enabled);
      setNotice(t("settings.port80DisabledNotice"));
    } catch (err) {
      setError(String(err));
    } finally {
      setPort80Busy(false);
    }
  };

  const handleToggleAutostart = async () => {
    setAutostartBusy(true);
    setError(null);
    try {
      const next = await api.setAutostartEnabled(!autostart);
      setAutostart(next);
    } catch (err) {
      setError(t("settings.autostartError", { error: String(err) }));
    } finally {
      setAutostartBusy(false);
    }
  };

  const handleInstallAgent = async (targetId: string, targetName: string) => {
    setError(null);
    setNotice(null);
    setAgentBusyId(targetId);
    try {
      const updated = await api.installAgent(targetId);
      setAgentSummary(updated);
      setNotice(t("agent.installedNotice", { name: targetName }));
    } catch (err) {
      setError(String(err));
    } finally {
      setAgentBusyId(null);
    }
  };

  const handleUninstallAgent = async (targetId: string, targetName: string) => {
    setError(null);
    setNotice(null);
    setAgentBusyId(targetId);
    try {
      const updated = await api.uninstallAgent(targetId);
      setAgentSummary(updated);
      setNotice(t("agent.removedNotice", { name: targetName }));
    } catch (err) {
      setError(String(err));
    } finally {
      setAgentBusyId(null);
    }
  };

  const handleSave = async () => {
    setError(null);
    if (draft.proxyPort < 1024 || draft.proxyPort > 65535) {
      setError(t("settings.errBadProxyPort"));
      return;
    }
    setSaving(true);
    try {
      const saved = await api.updateSettings(draft);
      onSettingsUpdated(saved);
      onClose();
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleCopy = async (text: string, setter: (v: boolean) => void) => {
    try {
      await navigator.clipboard.writeText(text);
      setter(true);
      setTimeout(() => setter(false), 1600);
    } catch {
      // ignore
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[2px]"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="flex max-h-[88vh] w-full max-w-[600px] flex-col overflow-hidden rounded-[14px] border shadow-2xl"
        style={{
          backgroundColor: "var(--bg-window)",
          borderColor: "var(--border-strong)",
        }}
      >
        <div
          className="flex shrink-0 items-center justify-between gap-3 border-b px-5 py-3"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center gap-3">
            <h2 className="m-0 text-[15px] font-semibold">
              {t("settings.title")}
            </h2>
            <div className="loyado-segmented">
              <button
                type="button"
                data-active={activeTab === "general"}
                onClick={() => {
                  setActiveTab("general");
                  setError(null);
                  setNotice(null);
                }}
              >
                {t("settings.tabGeneral")}
              </button>
              <button
                type="button"
                data-active={activeTab === "agent"}
                onClick={() => {
                  setActiveTab("agent");
                  setError(null);
                  setNotice(null);
                }}
              >
                {t("settings.tabAgent")}
              </button>
            </div>
          </div>

          <button
            type="button"
            onClick={onClose}
            className="loyado-btn-ghost flex h-7 w-7 cursor-pointer items-center justify-center rounded-[7px] border-0"
          >
            <X size={16} />
          </button>
        </div>

        <div className="flex flex-1 flex-col gap-5 overflow-y-auto px-5 py-4">
          {activeTab === "general" ? (
            <>
              {/* Port 80 macOS pf forwarding */}
              <section
                className="rounded-[10px] border p-4"
                style={{
                  backgroundColor: "var(--bg-surface)",
                  borderColor: "var(--border-subtle)",
                }}
              >
                <div className="flex items-start gap-2.5">
                  {port80?.enabled ? (
                    <ShieldCheck
                      size={18}
                      className="mt-0.5 shrink-0"
                      style={{ color: "var(--status-running)" }}
                    />
                  ) : (
                    <ShieldAlert
                      size={18}
                      className="mt-0.5 shrink-0"
                      style={{ color: "var(--status-starting)" }}
                    />
                  )}
                  <div>
                    <div className="text-[14px] font-semibold">
                      {t("settings.port80Title")}
                    </div>
                    <p
                      className="mt-1 mb-0 text-[12.5px] leading-relaxed"
                      style={{ color: "var(--text-secondary)" }}
                    >
                      {t("settings.port80Desc", {
                        port: port80?.proxyPort ?? draft.proxyPort,
                      })}
                    </p>
                  </div>
                </div>

                <div className="mt-3.5 flex flex-wrap items-center justify-between gap-2">
                  <div
                    className="text-[12.5px] font-medium"
                    style={{
                      color: port80?.enabled
                        ? "var(--status-running)"
                        : "var(--text-muted)",
                    }}
                  >
                    {port80 === null
                      ? t("settings.port80Checking")
                      : port80.enabled
                      ? t("settings.port80Active", { port: port80.proxyPort })
                      : t("settings.port80Inactive")}
                  </div>

                  <div className="flex items-center gap-2">
                    {port80?.anchorInstalled && (
                      <button
                        type="button"
                        disabled={port80Busy}
                        onClick={handleDisablePort80}
                        className="loyado-btn loyado-btn-danger"
                      >
                        {t("settings.port80Uninstall")}
                      </button>
                    )}
                    <button
                      type="button"
                      disabled={port80Busy}
                      onClick={handleEnablePort80}
                      className="loyado-btn loyado-btn-primary"
                    >
                      {port80Busy && (
                        <Loader2 size={13} className="animate-spin" />
                      )}
                      <span>
                        {port80?.enabled
                          ? t("settings.port80Reconfigure")
                          : t("settings.port80Enable")}
                      </span>
                    </button>
                  </div>
                </div>

                {port80 && (
                  <div className="mt-3">
                    <button
                      type="button"
                      onClick={() => setShowScript((v) => !v)}
                      className="flex cursor-pointer items-center gap-1 border-0 bg-transparent p-0 text-[12px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {showScript ? (
                        <ChevronDown size={13} />
                      ) : (
                        <ChevronRight size={13} />
                      )}
                      <span>{t("settings.port80ViewScript")}</span>
                    </button>
                    {showScript && (
                      <div className="relative mt-2">
                        <pre
                          className="font-mono-code selectable m-0 max-h-40 overflow-auto rounded-[8px] border p-2.5 text-[11.5px] leading-relaxed"
                          style={{
                            backgroundColor: "var(--bg-terminal)",
                            borderColor: "var(--border-subtle)",
                            color: "var(--text-secondary)",
                          }}
                        >
                          {port80.installScript}
                        </pre>
                        <button
                          type="button"
                          onClick={() =>
                            handleCopy(port80.installScript, setCopiedScript)
                          }
                          className="loyado-btn absolute top-2 right-2 h-6 px-2 text-[11.5px]"
                        >
                          {copiedScript ? (
                            <Check size={11} />
                          ) : (
                            <Copy size={11} />
                          )}
                          <span>
                            {copiedScript ? t("common.copied") : t("common.copy")}
                          </span>
                        </button>
                      </div>
                    )}
                  </div>
                )}
              </section>

              {/* General, Language & Appearance */}
              <section className="flex flex-col gap-3.5">
                <div className="flex items-center justify-between gap-4">
                  <div>
                    <div className="text-[13.5px] font-medium">
                      {t("settings.language")}
                    </div>
                    <div
                      className="text-[12px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {t("settings.languageDesc")}
                    </div>
                  </div>
                  <select
                    value={draft.language}
                    onChange={(e) =>
                      setDraft({
                        ...draft,
                        language: e.target.value as LanguageCode,
                      })
                    }
                    className="loyado-input w-44"
                  >
                    <option value="auto">{t("settings.languageAuto")}</option>
                    {SUPPORTED_LANGUAGES.map((lang) => (
                      <option key={lang.code} value={lang.code}>
                        {lang.nativeName}
                      </option>
                    ))}
                  </select>
                </div>

                <div
                  className="flex items-center justify-between gap-4 border-t pt-3.5"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <div>
                    <div className="text-[13.5px] font-medium">
                      {t("settings.appearance")}
                    </div>
                    <div
                      className="text-[12px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {t("settings.appearanceDesc")}
                    </div>
                  </div>
                  <div className="loyado-segmented">
                    {(
                      [
                        ["system", t("settings.themeSystem")],
                        ["light", t("settings.themeLight")],
                        ["dark", t("settings.themeDark")],
                      ] as [ThemeMode, string][]
                    ).map(([mode, label]) => (
                      <button
                        key={mode}
                        type="button"
                        data-active={draft.theme === mode}
                        onClick={() => setDraft({ ...draft, theme: mode })}
                      >
                        {label}
                      </button>
                    ))}
                  </div>
                </div>

                <div
                  className="flex items-center justify-between gap-4 border-t pt-3.5"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <div>
                    <div className="text-[13.5px] font-medium">
                      {t("settings.autostart")}
                    </div>
                    <div
                      className="text-[12px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {t("settings.autostartDesc")}
                    </div>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={autostart}
                    disabled={autostartBusy}
                    onClick={handleToggleAutostart}
                    className="relative h-6 w-11 cursor-pointer rounded-full border-0 p-0.5"
                    style={{
                      backgroundColor: autostart
                        ? "var(--accent)"
                        : "var(--border-strong)",
                      transition: "background-color 160ms var(--ease-out)",
                    }}
                  >
                    <span
                      className="block h-5 w-5 rounded-full bg-white shadow-sm"
                      style={{
                        transform: autostart
                          ? "translateX(20px)"
                          : "translateX(0)",
                        transition: "transform 160ms var(--ease-out)",
                      }}
                    />
                  </button>
                </div>

                <div
                  className="grid grid-cols-2 gap-3 border-t pt-3.5"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <div>
                    <label className="mb-1.5 block text-[13px] font-medium">
                      {t("settings.defaultEditor")}
                    </label>
                    <select
                      value={draft.preferredEditor}
                      onChange={(e) =>
                        setDraft({ ...draft, preferredEditor: e.target.value })
                      }
                      className="loyado-input"
                    >
                      <option value="auto">{t("settings.autoEditor")}</option>
                      {editors.map((ed) => (
                        <option key={ed.id} value={ed.id}>
                          {ed.name}
                          {ed.installed ? "" : t("settings.notInstalled")}
                        </option>
                      ))}
                    </select>
                  </div>

                  <div>
                    <label className="mb-1.5 block text-[13px] font-medium">
                      {t("settings.defaultTerminal")}
                    </label>
                    <select
                      value={draft.preferredTerminal}
                      onChange={(e) =>
                        setDraft({
                          ...draft,
                          preferredTerminal: e.target.value,
                        })
                      }
                      className="loyado-input"
                    >
                      {terminals.map((term) => (
                        <option key={term.id} value={term.appName}>
                          {term.name}
                          {term.installed ? "" : t("settings.notInstalled")}
                        </option>
                      ))}
                    </select>
                  </div>
                </div>

                <div
                  className="flex items-center justify-between gap-4 border-t pt-3.5"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <div>
                    <div className="text-[13.5px] font-medium">
                      {t("settings.proxyPort")}
                    </div>
                    <div
                      className="text-[12px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {t("settings.proxyPortDesc")}
                    </div>
                  </div>
                  <input
                    type="number"
                    min={1024}
                    max={65535}
                    value={draft.proxyPort}
                    onChange={(e) =>
                      setDraft({
                        ...draft,
                        proxyPort: Number.parseInt(e.target.value, 10) || 18080,
                      })
                    }
                    className="loyado-input font-mono-code w-28"
                  />
                </div>
              </section>
            </>
          ) : (
            /* AI Agent Integration tab */
            <div className="flex flex-col gap-4">
              <div>
                <div className="text-[14px] font-semibold">
                  {t("agent.title")}
                </div>
                <p
                  className="mt-1 mb-0 text-[12.5px] leading-relaxed"
                  style={{ color: "var(--text-secondary)" }}
                >
                  {t("agent.desc")}
                </p>
              </div>

              <div
                className="divide-y overflow-hidden rounded-[10px] border"
                style={{
                  backgroundColor: "var(--bg-surface)",
                  borderColor: "var(--border-subtle)",
                }}
              >
                {agentSummary === null ? (
                  <div
                    className="p-4 text-[13px]"
                    style={{ color: "var(--text-muted)" }}
                  >
                    {t("agent.loading")}
                  </div>
                ) : (
                  agentSummary.targets.map((target) => {
                    const installed = target.mcpPath
                      ? target.mcpInstalled && target.skillInstalled
                      : target.skillInstalled;
                    const partial =
                      target.mcpInstalled || target.skillInstalled;
                    const busy = agentBusyId === target.id;

                    const statusText = installed
                      ? target.mcpPath
                        ? t("agent.statusInstalledBoth")
                        : t("agent.statusInstalledSkill")
                      : partial
                      ? t("agent.statusPartial")
                      : target.detected
                      ? t("agent.statusDetected")
                      : t("agent.statusNotConfigured");

                    const descKey = AGENT_DESC_KEYS[target.id];
                    const description = descKey ? t(descKey) : target.description;

                    return (
                      <div
                        key={target.id}
                        className="flex items-center justify-between gap-3 px-4 py-3"
                        style={{ borderColor: "var(--border-subtle)" }}
                      >
                        <div className="min-w-0">
                          <div className="flex items-center gap-2">
                            <span className="text-[13.5px] font-semibold">
                              {target.name}
                            </span>
                            <span
                              className="text-[12px] font-medium"
                              style={{
                                color: installed
                                  ? "var(--status-running)"
                                  : "var(--text-muted)",
                              }}
                            >
                              {statusText}
                            </span>
                          </div>
                          <div
                            className="mt-0.5 text-[12px]"
                            style={{ color: "var(--text-muted)" }}
                          >
                            {description}
                          </div>
                        </div>

                        <div className="flex shrink-0 items-center gap-1.5">
                          {partial && (
                            <button
                              type="button"
                              disabled={busy}
                              onClick={() =>
                                handleUninstallAgent(target.id, target.name)
                              }
                              className="loyado-btn loyado-btn-danger h-7 px-2.5 text-[12px]"
                            >
                              {t("agent.remove")}
                            </button>
                          )}
                          <button
                            type="button"
                            disabled={busy}
                            onClick={() =>
                              handleInstallAgent(target.id, target.name)
                            }
                            className={`loyado-btn h-7 px-3 text-[12px] ${
                              installed ? "" : "loyado-btn-primary"
                            }`}
                          >
                            {busy && (
                              <Loader2 size={12} className="animate-spin" />
                            )}
                            <span>
                              {installed
                                ? t("agent.syncUpdate")
                                : t("agent.oneClickSetup")}
                            </span>
                          </button>
                        </div>
                      </div>
                    );
                  })
                )}
              </div>

              {agentSummary && (
                <section className="flex flex-col gap-2">
                  <div className="flex items-center justify-between">
                    <span className="text-[13px] font-medium">
                      {t("agent.genericMcpTitle")}
                    </span>
                    <button
                      type="button"
                      onClick={() =>
                        handleCopy(agentSummary.mcpJsonSnippet, setCopiedMcp)
                      }
                      className="loyado-btn h-7 px-2.5 text-[12px]"
                    >
                      {copiedMcp ? <Check size={12} /> : <Copy size={12} />}
                      <span>
                        {copiedMcp
                          ? t("agent.copiedJson")
                          : t("agent.copyConfig")}
                      </span>
                    </button>
                  </div>
                  <pre
                    className="font-mono-code selectable m-0 overflow-x-auto rounded-[8px] border p-3 text-[12px] leading-relaxed"
                    style={{
                      backgroundColor: "var(--bg-terminal)",
                      borderColor: "var(--border-subtle)",
                      color: "var(--text-secondary)",
                    }}
                  >
                    {agentSummary.mcpJsonSnippet}
                  </pre>
                </section>
              )}

              {agentSummary && (
                <section
                  className="border-t pt-3"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <div className="flex items-center justify-between">
                    <button
                      type="button"
                      onClick={() => setShowSkillMd((v) => !v)}
                      className="flex cursor-pointer items-center gap-1 border-0 bg-transparent p-0 text-[13px] font-medium"
                      style={{ color: "var(--text-secondary)" }}
                    >
                      {showSkillMd ? (
                        <ChevronDown size={14} />
                      ) : (
                        <ChevronRight size={14} />
                      )}
                      <span>{t("agent.viewSkill")}</span>
                    </button>
                    <button
                      type="button"
                      onClick={() =>
                        handleCopy(agentSummary.skillMarkdown, setCopiedSkill)
                      }
                      className="loyado-btn h-7 px-2.5 text-[12px]"
                    >
                      {copiedSkill ? <Check size={12} /> : <Copy size={12} />}
                      <span>
                        {copiedSkill
                          ? t("agent.copiedSkill")
                          : t("agent.copySkill")}
                      </span>
                    </button>
                  </div>
                  {showSkillMd && (
                    <pre
                      className="font-mono-code selectable mt-2 mb-0 max-h-48 overflow-auto rounded-[8px] border p-3 text-[11.5px] leading-relaxed"
                      style={{
                        backgroundColor: "var(--bg-terminal)",
                        borderColor: "var(--border-subtle)",
                        color: "var(--text-secondary)",
                      }}
                    >
                      {agentSummary.skillMarkdown}
                    </pre>
                  )}
                </section>
              )}
            </div>
          )}

          {notice && (
            <div
              className="rounded-[8px] px-3 py-2 text-[13px]"
              style={{
                backgroundColor: "var(--accent-soft)",
                color: "var(--accent)",
              }}
            >
              {notice}
            </div>
          )}

          {error && (
            <div
              className="rounded-[8px] px-3 py-2 text-[13px]"
              style={{
                backgroundColor: "var(--danger-soft)",
                color: "var(--danger)",
              }}
            >
              {error}
            </div>
          )}
        </div>

        <div
          className="flex shrink-0 items-center justify-end gap-2 border-t px-5 py-3.5"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          {activeTab === "general" ? (
            <>
              <button type="button" onClick={onClose} className="loyado-btn">
                {t("common.cancel")}
              </button>
              <button
                type="button"
                disabled={saving}
                onClick={handleSave}
                className="loyado-btn loyado-btn-primary"
              >
                {saving ? t("common.saving") : t("settings.saveSettings")}
              </button>
            </>
          ) : (
            <button
              type="button"
              onClick={onClose}
              className="loyado-btn loyado-btn-primary"
            >
              {t("common.done")}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
