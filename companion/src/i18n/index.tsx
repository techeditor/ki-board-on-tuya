/* i18n (R2). Every user-facing string resolves through t(key, vars?); no inline
 * literals in components. Fallback chain: selected locale → en → key name. */
import { createContext, useContext, type ReactNode } from "react";

import { HOST_OS, type HostOs } from "../app/platform";
import en from "./en.json";
import zh from "./zh.json";

export type Locale = "en" | "zh";

const CATALOGS: Record<Locale, Record<string, string>> = { en, zh };

export const LOCALES: { id: Locale; label: string }[] = [
  { id: "en", label: "English" },
  { id: "zh", label: "中文" },
];

const DEFAULT_LOCALE: Locale = "zh";

export function isLocale(v: unknown): v is Locale {
  return v === "en" || v === "zh";
}

/** Catalog text for a key. On macOS a `<key>@macos` entry wins, so Windows
 *  wording is never touched by the macOS port. */
function lookup(locale: Locale, key: string, os: HostOs): string | undefined {
  if (os === "macos") {
    const mac = `${key}@macos`;
    const hit = CATALOGS[locale]?.[mac] ?? CATALOGS.en[mac];
    if (hit !== undefined) return hit;
  }
  return CATALOGS[locale]?.[key] ?? CATALOGS.en[key];
}

/** Resolve a key with {var} interpolation; falls back locale → en → key. */
export function translate(
  locale: Locale,
  key: string,
  vars?: Record<string, string | number>,
  os: HostOs = HOST_OS,
): string {
  const raw = lookup(locale, key, os) ?? key;
  if (!vars) return raw;
  return raw.replace(/\{(\w+)\}/g, (_m, name: string) =>
    name in vars ? String(vars[name]) : `{${name}}`,
  );
}

type I18nCtx = { locale: Locale; setLocale: (l: Locale) => void; t: (key: string, vars?: Record<string, string | number>) => string };
const Ctx = createContext<I18nCtx>({
  locale: DEFAULT_LOCALE,
  setLocale: () => {},
  t: (k) => translate(DEFAULT_LOCALE, k),
});

export function useI18n(): I18nCtx {
  return useContext(Ctx);
}

export function I18nProvider({
  locale,
  setLocale,
  children,
}: {
  locale: Locale;
  setLocale: (l: Locale) => void;
  children: ReactNode;
}) {
  const t = (key: string, vars?: Record<string, string | number>) => translate(locale, key, vars);
  return <Ctx.Provider value={{ locale, setLocale, t }}>{children}</Ctx.Provider>;
}
