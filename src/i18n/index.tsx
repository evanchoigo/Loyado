import { createContext, useContext, useEffect, useMemo } from "react";
import type { LanguageCode } from "../types";
import { en, type TranslationDict, type TranslationKey } from "./locales/en";
import { zhCN } from "./locales/zh-CN";
import { zhTW } from "./locales/zh-TW";
import { ja } from "./locales/ja";
import { ko } from "./locales/ko";
import { es } from "./locales/es";
import { fr } from "./locales/fr";
import { de } from "./locales/de";

export type ResolvedLocale = Exclude<LanguageCode, "auto">;

export const SUPPORTED_LANGUAGES: { code: ResolvedLocale; nativeName: string }[] = [
  { code: "zh-CN", nativeName: "简体中文" },
  { code: "zh-TW", nativeName: "繁體中文" },
  { code: "en", nativeName: "English" },
  { code: "ja", nativeName: "日本語" },
  { code: "ko", nativeName: "한국어" },
  { code: "es", nativeName: "Español" },
  { code: "fr", nativeName: "Français" },
  { code: "de", nativeName: "Deutsch" },
];

const LOCALES: Record<ResolvedLocale, TranslationDict> = {
  en,
  "zh-CN": zhCN,
  "zh-TW": zhTW,
  ja,
  ko,
  es,
  fr,
  de,
};

export function resolveLocale(code: LanguageCode | string | undefined): ResolvedLocale {
  if (code && code !== "auto" && code in LOCALES) {
    return code as ResolvedLocale;
  }
  const nav = (typeof navigator !== "undefined" ? navigator.language : "en").toLowerCase();
  if (nav.startsWith("zh")) {
    if (nav.includes("tw") || nav.includes("hk") || nav.includes("mo") || nav.includes("hant")) {
      return "zh-TW";
    }
    return "zh-CN";
  }
  if (nav.startsWith("ja")) return "ja";
  if (nav.startsWith("ko")) return "ko";
  if (nav.startsWith("es")) return "es";
  if (nav.startsWith("fr")) return "fr";
  if (nav.startsWith("de")) return "de";
  return "en";
}

export function translate(
  locale: ResolvedLocale,
  key: TranslationKey,
  vars?: Record<string, string | number>
): string {
  const dict = LOCALES[locale] ?? en;
  let str = dict[key] ?? en[key] ?? key;
  if (vars) {
    for (const [k, v] of Object.entries(vars)) {
      str = str.replaceAll(`{${k}}`, String(v));
    }
  }
  return str;
}

interface I18nContextValue {
  language: LanguageCode;
  locale: ResolvedLocale;
  t: (key: TranslationKey, vars?: Record<string, string | number>) => string;
}

const I18nContext = createContext<I18nContextValue>({
  language: "auto",
  locale: "en",
  t: (key, vars) => translate("en", key, vars),
});

export function I18nProvider({
  language,
  children,
}: {
  language: LanguageCode;
  children: React.ReactNode;
}) {
  const locale = resolveLocale(language);

  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  const value = useMemo<I18nContextValue>(
    () => ({
      language,
      locale,
      t: (key, vars) => translate(locale, key, vars),
    }),
    [language, locale]
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n() {
  return useContext(I18nContext);
}

export type { TranslationKey };
