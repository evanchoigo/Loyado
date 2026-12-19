import { FolderPlus } from "lucide-react";
import { useI18n } from "../i18n";

interface EmptyStateProps {
  onAddApp: () => void;
}

export function EmptyState({ onAddApp }: EmptyStateProps) {
  const { t } = useI18n();

  return (
    <main className="flex flex-1 flex-col">
      <div data-tauri-drag-region className="h-[34px] shrink-0" />
      <div className="flex flex-1 items-center justify-center px-8 pb-12">
        <div className="max-w-[400px] text-center">
          <h1 className="m-0 text-[20px] font-semibold tracking-[-0.02em]">
            {t("empty.title")}
          </h1>
          <p
            className="mt-2.5 mb-6 text-[14px] leading-relaxed"
            style={{ color: "var(--text-secondary)" }}
          >
            {t("empty.desc")}
          </p>
          <button
            type="button"
            onClick={onAddApp}
            className="loyado-btn loyado-btn-primary h-9 px-4 text-[13.5px]"
          >
            <FolderPlus size={15} />
            <span>{t("empty.cta")}</span>
          </button>
        </div>
      </div>
    </main>
  );
}
