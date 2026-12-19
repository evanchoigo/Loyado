import { useEffect, useState } from "react";
import { ChevronDown, ChevronRight, FolderOpen, X } from "lucide-react";
import { useI18n } from "../i18n";
import { api } from "../lib/api";
import type {
  AppConfig,
  AppInput,
  DetectedProject,
  PackageManager,
  PortMode,
} from "../types";

interface AppFormModalProps {
  editingApp: AppConfig | null;
  port80Enabled: boolean;
  proxyBoundPort: number;
  onClose: () => void;
  onSaved: (app: AppConfig) => void;
}

function normalizeSlugInput(raw: string): string {
  return raw
    .toLowerCase()
    .replace(/[^a-z0-9-]+/g, "-")
    .replace(/-+/g, "-");
}

function envToText(env: Record<string, string>): string {
  return Object.entries(env)
    .map(([k, v]) => `${k}=${v}`)
    .join("\n");
}

function textToEnv(text: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const line of text.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#")) continue;
    const idx = trimmed.indexOf("=");
    if (idx > 0) {
      const key = trimmed.slice(0, idx).trim();
      const val = trimmed.slice(idx + 1).trim();
      if (key) out[key] = val;
    }
  }
  return out;
}

export function AppFormModal({
  editingApp,
  port80Enabled,
  proxyBoundPort,
  onClose,
  onSaved,
}: AppFormModalProps) {
  const { t } = useI18n();
  const [cwd, setCwd] = useState(editingApp?.cwd ?? "");
  const [name, setName] = useState(editingApp?.name ?? "");
  const [slug, setSlug] = useState(editingApp?.slug ?? "");
  const [packageManager, setPackageManager] = useState<PackageManager>(
    editingApp?.packageManager ?? "pnpm"
  );
  const [script, setScript] = useState(editingApp?.script ?? "dev");
  const [customCommand, setCustomCommand] = useState(
    editingApp?.customCommand ?? ""
  );
  const [framework, setFramework] = useState<string | null>(
    editingApp?.framework ?? null
  );
  const [portMode, setPortMode] = useState<PortMode>(
    editingApp?.portMode ?? "auto"
  );
  const [fixedPort, setFixedPort] = useState(
    editingApp?.fixedPort ? String(editingApp.fixedPort) : "3000"
  );
  const [extraArgs, setExtraArgs] = useState(editingApp?.extraArgs ?? "");
  const [envText, setEnvText] = useState(
    editingApp ? envToText(editingApp.env) : ""
  );

  const [detected, setDetected] = useState<DetectedProject | null>(null);
  const [showAdvanced, setShowAdvanced] = useState(
    Boolean(
      editingApp &&
        (editingApp.extraArgs.trim() || Object.keys(editingApp.env).length > 0)
    )
  );
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (editingApp?.cwd) {
      api
        .inspectProject(editingApp.cwd)
        .then((info) => setDetected(info))
        .catch(() => {});
    }
  }, [editingApp?.cwd]);

  const handlePickFolder = async () => {
    setError(null);
    try {
      const folder = await api.pickFolder();
      if (!folder) return;
      setCwd(folder);
      const info = await api.inspectProject(folder);
      setDetected(info);
      if (!editingApp || !name.trim()) setName(info.name);
      if (!editingApp || !slug.trim()) setSlug(info.suggestedSlug);
      setPackageManager(info.packageManager);
      setFramework(info.framework);
      if (info.recommendedScript) {
        setScript(info.recommendedScript);
      } else if (info.scripts.length > 0) {
        setScript(info.scripts[0].name);
      }
    } catch (err) {
      setError(String(err));
    }
  };

  const handleInspectPathBlur = async () => {
    const trimmed = cwd.trim();
    if (!trimmed || detected?.cwd === trimmed) return;
    try {
      const info = await api.inspectProject(trimmed);
      setDetected(info);
      if (!name.trim()) setName(info.name);
      if (!slug.trim()) setSlug(info.suggestedSlug);
      if (!editingApp) {
        setPackageManager(info.packageManager);
        setFramework(info.framework);
        if (info.recommendedScript) setScript(info.recommendedScript);
      }
    } catch {
      // User may still be typing path
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    const cleanSlug = slug.trim().replace(/^-+|-+$/g, "");
    if (!cwd.trim()) {
      setError(t("form.errNoDir"));
      return;
    }
    if (!name.trim()) {
      setError(t("form.errNoName"));
      return;
    }
    if (!cleanSlug) {
      setError(t("form.errNoSlug"));
      return;
    }
    if (packageManager === "custom" && !customCommand.trim()) {
      setError(t("form.errNoCustomCmd"));
      return;
    }

    let parsedPort: number | null = null;
    if (portMode === "fixed") {
      const n = Number.parseInt(fixedPort, 10);
      if (Number.isNaN(n) || n < 1024 || n > 65535) {
        setError(t("form.errBadPort"));
        return;
      }
      parsedPort = n;
    }

    const payload: AppInput = {
      id: editingApp?.id ?? null,
      name: name.trim(),
      slug: cleanSlug,
      cwd: cwd.trim(),
      packageManager,
      script: packageManager === "custom" ? null : script.trim() || "dev",
      customCommand:
        packageManager === "custom" ? customCommand.trim() : null,
      framework,
      portMode,
      fixedPort: parsedPort,
      extraArgs: extraArgs.trim(),
      env: textToEnv(envText),
    };

    setSubmitting(true);
    try {
      const saved = await api.upsertApp(payload);
      onSaved(saved);
    } catch (err) {
      setError(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const previewHost = port80Enabled
    ? `http://${slug.trim() || "your-app"}.localhost`
    : `http://${slug.trim() || "your-app"}.localhost:${proxyBoundPort}`;

  const selectedScriptBody = detected?.scripts.find(
    (s) => s.name === script
  )?.command;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[2px]"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="flex max-h-[88vh] w-full max-w-[540px] flex-col overflow-hidden rounded-[14px] border shadow-2xl"
        style={{
          backgroundColor: "var(--bg-window)",
          borderColor: "var(--border-strong)",
        }}
      >
        <div
          className="flex shrink-0 items-center justify-between border-b px-5 py-3.5"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <h2 className="m-0 text-[15px] font-semibold">
            {editingApp ? t("form.editTitle") : t("form.addTitle")}
          </h2>
          <button
            type="button"
            onClick={onClose}
            className="loyado-btn-ghost flex h-7 w-7 cursor-pointer items-center justify-center rounded-[7px] border-0"
          >
            <X size={16} />
          </button>
        </div>

        <form
          onSubmit={handleSubmit}
          className="flex flex-1 flex-col gap-4 overflow-y-auto px-5 py-4"
        >
          {/* Project folder */}
          <div>
            <label className="mb-1.5 block text-[13px] font-medium">
              {t("form.projectDir")}
            </label>
            <div className="flex gap-2">
              <input
                type="text"
                value={cwd}
                onChange={(e) => setCwd(e.target.value)}
                onBlur={handleInspectPathBlur}
                placeholder="/Users/.../my-web-app"
                className="loyado-input font-mono-code text-[12.5px]"
              />
              <button
                type="button"
                onClick={handlePickFolder}
                className="loyado-btn shrink-0"
              >
                <FolderOpen size={14} />
                <span>{t("form.chooseFolder")}</span>
              </button>
            </div>
            {detected && (
              <div
                className="mt-1.5 text-[12px]"
                style={{ color: "var(--text-muted)" }}
              >
                {detected.hasPackageJson
                  ? t("form.detectedPkg", {
                      framework: detected.framework
                        ? ` · ${detected.framework}`
                        : "",
                      count: detected.scripts.length,
                    })
                  : t("form.noPkg")}
              </div>
            )}
          </div>

          {/* Name & Subdomain */}
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="mb-1.5 block text-[13px] font-medium">
                {t("form.appName")}
              </label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder={t("form.appNamePlaceholder")}
                className="loyado-input"
              />
            </div>

            <div>
              <label className="mb-1.5 block text-[13px] font-medium">
                {t("form.subdomain")}
              </label>
              <div className="flex items-center">
                <input
                  type="text"
                  value={slug}
                  onChange={(e) => setSlug(normalizeSlugInput(e.target.value))}
                  placeholder="admin"
                  className="loyado-input font-mono-code rounded-r-none border-r-0"
                />
                <span
                  className="font-mono-code flex h-[34px] shrink-0 items-center rounded-r-[8px] border px-2.5 text-[12px]"
                  style={{
                    backgroundColor: "var(--bg-subtle)",
                    borderColor: "var(--border-subtle)",
                    color: "var(--text-muted)",
                  }}
                >
                  .localhost
                </span>
              </div>
            </div>
          </div>

          <div
            className="font-mono-code -mt-2 text-[12px]"
            style={{ color: "var(--accent)" }}
          >
            {t("form.previewUrl", { url: previewHost })}
          </div>

          {/* Package manager & Script */}
          <div>
            <label className="mb-1.5 block text-[13px] font-medium">
              {t("form.startMethod")}
            </label>
            <div className="loyado-segmented w-full">
              {(["pnpm", "npm", "bun", "yarn", "custom"] as PackageManager[]).map(
                (pm) => (
                  <button
                    key={pm}
                    type="button"
                    data-active={packageManager === pm}
                    onClick={() => setPackageManager(pm)}
                    className="flex-1"
                  >
                    {pm === "custom" ? t("form.custom") : pm}
                  </button>
                )
              )}
            </div>

            {packageManager === "custom" ? (
              <div className="mt-2.5">
                <input
                  type="text"
                  value={customCommand}
                  onChange={(e) => setCustomCommand(e.target.value)}
                  placeholder={t("form.customCmdPlaceholder")}
                  className="loyado-input font-mono-code text-[12.5px]"
                />
              </div>
            ) : (
              <div className="mt-2.5">
                {detected && detected.scripts.length > 0 ? (
                  <select
                    value={script}
                    onChange={(e) => setScript(e.target.value)}
                    className="loyado-input font-mono-code text-[12.5px]"
                  >
                    {detected.scripts.map((s) => (
                      <option key={s.name} value={s.name}>
                        {s.name}: {s.command}
                      </option>
                    ))}
                  </select>
                ) : (
                  <input
                    type="text"
                    value={script}
                    onChange={(e) => setScript(e.target.value)}
                    placeholder="dev"
                    className="loyado-input font-mono-code text-[12.5px]"
                  />
                )}
                {selectedScriptBody && (
                  <div
                    className="font-mono-code mt-1 truncate text-[12px]"
                    style={{ color: "var(--text-muted)" }}
                  >
                    {t("form.scriptBody", { command: selectedScriptBody })}
                  </div>
                )}
              </div>
            )}
          </div>

          {/* Port Strategy */}
          <div>
            <label className="mb-1.5 block text-[13px] font-medium">
              {t("form.portStrategy")}
            </label>
            <div className="flex items-center gap-3">
              <div className="loyado-segmented">
                <button
                  type="button"
                  data-active={portMode === "auto"}
                  onClick={() => setPortMode("auto")}
                >
                  {t("form.portAuto")}
                </button>
                <button
                  type="button"
                  data-active={portMode === "fixed"}
                  onClick={() => setPortMode("fixed")}
                >
                  {t("form.portFixed")}
                </button>
              </div>

              {portMode === "fixed" && (
                <input
                  type="number"
                  min={1024}
                  max={65535}
                  value={fixedPort}
                  onChange={(e) => setFixedPort(e.target.value)}
                  className="loyado-input font-mono-code w-28"
                  placeholder="3000"
                />
              )}
            </div>
            <div
              className="mt-1.5 text-[12px]"
              style={{ color: "var(--text-muted)" }}
            >
              {portMode === "auto"
                ? t("form.portAutoHint")
                : t("form.portFixedHint")}
            </div>
          </div>

          {/* Collapsible Advanced: Extra args & env */}
          <div
            className="border-t pt-3"
            style={{ borderColor: "var(--border-subtle)" }}
          >
            <button
              type="button"
              onClick={() => setShowAdvanced((v) => !v)}
              className="flex cursor-pointer items-center gap-1.5 border-0 bg-transparent p-0 text-[13px] font-medium"
              style={{ color: "var(--text-secondary)" }}
            >
              {showAdvanced ? (
                <ChevronDown size={14} />
              ) : (
                <ChevronRight size={14} />
              )}
              <span>{t("form.advancedToggle")}</span>
            </button>

            {showAdvanced && (
              <div className="mt-3 flex flex-col gap-3">
                <div>
                  <label
                    className="mb-1 block text-[12.5px]"
                    style={{ color: "var(--text-secondary)" }}
                  >
                    {t("form.extraArgs")}
                  </label>
                  <input
                    type="text"
                    value={extraArgs}
                    onChange={(e) => setExtraArgs(e.target.value)}
                    placeholder="--host 127.0.0.1"
                    className="loyado-input font-mono-code text-[12.5px]"
                  />
                </div>
                <div>
                  <label
                    className="mb-1 block text-[12.5px]"
                    style={{ color: "var(--text-secondary)" }}
                  >
                    {t("form.envVars")}
                  </label>
                  <textarea
                    rows={3}
                    value={envText}
                    onChange={(e) => setEnvText(e.target.value)}
                    placeholder={"NODE_ENV=development\nAPI_BASE=http://api.localhost"}
                    className="loyado-input font-mono-code py-2 text-[12.5px]"
                    style={{ height: "auto", resize: "vertical" }}
                  />
                </div>
              </div>
            )}
          </div>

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

          {/* Footer actions */}
          <div
            className="flex items-center justify-end gap-2 border-t pt-3.5"
            style={{ borderColor: "var(--border-subtle)" }}
          >
            <button type="button" onClick={onClose} className="loyado-btn">
              {t("common.cancel")}
            </button>
            <button
              type="submit"
              disabled={submitting}
              className="loyado-btn loyado-btn-primary"
            >
              {submitting
                ? t("common.saving")
                : editingApp
                ? t("form.saveChanges")
                : t("form.addApp")}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
