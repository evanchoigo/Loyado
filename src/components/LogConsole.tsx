import { useEffect, useMemo, useRef, useState } from "react";
import { ArrowDownToLine, Check, Copy, Search, Trash2, X } from "lucide-react";
import { useI18n } from "../i18n";
import { parseAnsi, stripAnsi } from "../lib/ansi";
import type { LogEntry } from "../types";

interface LogConsoleProps {
  appName: string;
  logs: LogEntry[];
  onClear: () => void;
}

function formatTime(ts: number): string {
  const d = new Date(ts);
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  const ss = String(d.getSeconds()).padStart(2, "0");
  return `${hh}:${mm}:${ss}`;
}

export function LogConsole({ appName, logs, onClear }: LogConsoleProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const [autoScroll, setAutoScroll] = useState(true);
  const [copied, setCopied] = useState(false);
  const scrollRef = useRef<HTMLDivElement | null>(null);

  const normalizedQuery = query.trim().toLowerCase();

  const filteredLogs = useMemo(() => {
    if (!normalizedQuery) return logs;
    return logs.filter((entry) =>
      stripAnsi(entry.text).toLowerCase().includes(normalizedQuery)
    );
  }, [logs, normalizedQuery]);

  useEffect(() => {
    if (!autoScroll) return;
    const el = scrollRef.current;
    if (el) {
      el.scrollTop = el.scrollHeight;
    }
  }, [filteredLogs.length, autoScroll]);

  const handleScroll = () => {
    const el = scrollRef.current;
    if (!el) return;
    const nearBottom = el.scrollHeight - el.scrollTop - el.clientHeight < 36;
    if (!nearBottom && autoScroll) {
      setAutoScroll(false);
    } else if (nearBottom && !autoScroll) {
      setAutoScroll(true);
    }
  };

  const handleCopyAll = async () => {
    const plain = filteredLogs
      .map((l) => `[${formatTime(l.timestamp)}] ${stripAnsi(l.text)}`)
      .join("\n");
    try {
      await navigator.clipboard.writeText(plain);
      setCopied(true);
      setTimeout(() => setCopied(false), 1600);
    } catch {
      // Clipboard unavailable
    }
  };

  return (
    <section
      className="flex min-h-0 flex-1 flex-col"
      style={{ backgroundColor: "var(--bg-terminal)" }}
    >
      {/* Log toolbar */}
      <div
        className="flex h-10 shrink-0 items-center justify-between gap-3 border-y px-4"
        style={{
          backgroundColor: "var(--bg-window)",
          borderColor: "var(--border-subtle)",
        }}
      >
        <div className="flex items-center gap-2.5">
          <span className="text-[13px] font-medium">{t("logs.title")}</span>
          <span
            className="tabular-nums text-[12px]"
            style={{ color: "var(--text-muted)" }}
          >
            {normalizedQuery
              ? t("logs.filteredCount", {
                  filtered: filteredLogs.length,
                  total: logs.length,
                })
              : t("logs.linesCount", { count: logs.length })}
          </span>
        </div>

        <div className="flex items-center gap-1.5">
          <div className="relative w-52">
            <Search
              size={13}
              className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2"
              style={{ color: "var(--text-muted)" }}
            />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t("logs.searchPlaceholder")}
              className="loyado-input pr-7 pl-8 text-[12.5px]"
              style={{ height: 26 }}
            />
            {query && (
              <button
                type="button"
                onClick={() => setQuery("")}
                className="absolute top-1/2 right-1.5 -translate-y-1/2 cursor-pointer border-0 bg-transparent p-0.5"
                style={{ color: "var(--text-muted)" }}
                title={t("logs.clearSearch")}
              >
                <X size={12} />
              </button>
            )}
          </div>

          <button
            type="button"
            onClick={() => {
              setAutoScroll(true);
              if (scrollRef.current) {
                scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
              }
            }}
            title={autoScroll ? t("logs.followOnTip") : t("logs.followOffTip")}
            className="loyado-btn-ghost flex h-[26px] cursor-pointer items-center gap-1 rounded-[6px] border-0 px-2 text-[12px]"
            style={{
              color: autoScroll ? "var(--accent)" : "var(--text-muted)",
              backgroundColor: autoScroll ? "var(--accent-soft)" : "transparent",
            }}
          >
            <ArrowDownToLine size={13} />
            <span>{t("logs.follow")}</span>
          </button>

          <button
            type="button"
            onClick={handleCopyAll}
            disabled={filteredLogs.length === 0}
            title={t("logs.copyLogs")}
            className="loyado-btn-ghost flex h-[26px] w-[26px] cursor-pointer items-center justify-center rounded-[6px] border-0 disabled:opacity-40"
          >
            {copied ? <Check size={13} /> : <Copy size={13} />}
          </button>

          <button
            type="button"
            onClick={onClear}
            disabled={logs.length === 0}
            title={t("logs.clearLogs")}
            className="loyado-btn-ghost flex h-[26px] w-[26px] cursor-pointer items-center justify-center rounded-[6px] border-0 disabled:opacity-40"
          >
            <Trash2 size={13} />
          </button>
        </div>
      </div>

      {/* Log stream output */}
      <div
        ref={scrollRef}
        onScroll={handleScroll}
        className="font-mono-code selectable min-h-0 flex-1 overflow-y-auto px-4 py-3 text-[12.5px] leading-[1.6]"
      >
        {filteredLogs.length === 0 ? (
          <div
            className="flex h-full items-center justify-center text-[13px]"
            style={{ color: "var(--text-muted)" }}
          >
            {logs.length === 0
              ? t("logs.emptyWaiting", { name: appName })
              : t("logs.emptyNoMatch")}
          </div>
        ) : (
          filteredLogs.map((entry) => {
            const segments = parseAnsi(entry.text);
            const isSystem = entry.stream === "system";

            return (
              <div
                key={entry.id}
                className="flex items-start gap-3 py-[1px] break-all whitespace-pre-wrap"
                style={{
                  color: isSystem ? "var(--accent)" : "var(--text-primary)",
                }}
              >
                <span
                  className="shrink-0 select-none text-[11.5px]"
                  style={{ color: "var(--text-muted)", opacity: 0.72 }}
                >
                  {formatTime(entry.timestamp)}
                </span>
                <span className="min-w-0 flex-1">
                  {segments.map((seg, idx) => (
                    <span
                      key={idx}
                      style={{
                        color: seg.fg,
                        backgroundColor: seg.bg,
                        fontWeight: seg.bold ? 600 : undefined,
                        opacity: seg.dim ? 0.65 : undefined,
                        fontStyle: seg.italic ? "italic" : undefined,
                        textDecoration: seg.underline ? "underline" : undefined,
                      }}
                    >
                      {seg.text}
                    </span>
                  ))}
                </span>
              </div>
            );
          })
        )}
      </div>
    </section>
  );
}
