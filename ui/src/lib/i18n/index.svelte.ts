import en from './locales/en.json';
import pl from './locales/pl.json';
import type { LanguagePreference, Locale } from '../types';

export type MessageKey = keyof typeof en;

const CATALOGS: Record<Locale, Record<string, string>> = {
  en,
  pl,
};

const STORAGE_KEY = 'med-journal-lang';

export function detectSystemLocale(): Locale {
  if (typeof navigator === 'undefined') return 'en';
  const lang = (navigator.language || 'en').toLowerCase();
  return lang === 'pl' || lang.startsWith('pl-') ? 'pl' : 'en';
}

export function resolveLocale(pref: LanguagePreference): Locale {
  return pref === 'system' ? detectSystemLocale() : pref;
}

export function getStoredLanguagePreference(): LanguagePreference {
  try {
    const val = localStorage.getItem(STORAGE_KEY);
    if (val === 'en' || val === 'pl') return val;
  } catch {
    // ignore storage restrictions
  }
  return 'system';
}

const initialPref = getStoredLanguagePreference();
const initialLocale = resolveLocale(initialPref);
let preference = $state<LanguagePreference>(initialPref);
let activeLocale = $state<Locale>(initialLocale);

function syncDocumentLang(locale: Locale) {
  if (typeof document !== 'undefined') {
    document.documentElement.lang = locale;
  }
}

syncDocumentLang(initialLocale);

export function getLanguagePreference(): LanguagePreference {
  return preference;
}

export function getActiveLocale(): Locale {
  return activeLocale;
}

export function setLanguagePreference(pref: LanguagePreference): Locale {
  preference = pref;
  activeLocale = resolveLocale(pref);
  syncDocumentLang(activeLocale);
  try {
    if (pref === 'system') {
      localStorage.removeItem(STORAGE_KEY);
    } else {
      localStorage.setItem(STORAGE_KEY, pref);
    }
  } catch {
    // ignore
  }
  return activeLocale;
}

export function t(key: MessageKey | string, vars?: Record<string, string | number>): string {
  const catalog = CATALOGS[activeLocale] ?? CATALOGS.en;
  let value = catalog[key] ?? CATALOGS.en[key] ?? key;
  if (vars) {
    for (const [k, v] of Object.entries(vars)) {
      value = value.replaceAll(`{${k}}`, String(v));
    }
  }
  return value;
}

/**
 * Translate a canonical clinical preset tag key (e.g. "headache" under "bp"),
 * falling back to returning free-text or legacy strings verbatim.
 */
export function tagLabel(
  namespace: 'bp' | 'seizure' | 'aura' | 'trigger' | 'post_ictal' | 'side_effect',
  raw: string,
): string {
  const fullKey = `tag.${namespace}.${raw}`;
  const catalog = CATALOGS[activeLocale] ?? CATALOGS.en;
  return catalog[fullKey] ?? CATALOGS.en[fullKey] ?? raw;
}
