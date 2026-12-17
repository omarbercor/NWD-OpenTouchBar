import React, { createContext, useCallback, useContext, useEffect, useState } from 'react';
import { enCore } from './enCore';
import { enPanels } from './enPanels';
import { esCore } from './esCore';
import { esPanels } from './esPanels';
import type { StudioLang, TranslationKey, TranslationVars } from './types';

export type { StudioLang, TranslationKey, TranslationVars };

const STORAGE_KEY = 'otb_studio_lang';
const EN: Record<TranslationKey, string> = { ...enCore, ...enPanels };
const ES: Record<TranslationKey, string> = { ...esCore, ...esPanels };

interface I18nContextValue {
  lang: StudioLang;
  setLang: (lang: StudioLang) => void;
  t: (key: TranslationKey, vars?: TranslationVars) => string;
}

const I18nContext = createContext<I18nContextValue | null>(null);

function detectInitialLang(): StudioLang {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEY);
    if (saved === 'en' || saved === 'es') return saved;
  } catch {
    // Ignore storage restriction in private windows.
  }
  const nav = (typeof navigator !== 'undefined' ? navigator.language : 'en').toLowerCase();
  return nav.startsWith('es') ? 'es' : 'en';
}

export function I18nProvider({ children }: { children: React.ReactNode }) {
  const [lang, setLangState] = useState<StudioLang>(detectInitialLang);

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  const setLang = useCallback((next: StudioLang) => {
    setLangState(next);
    try {
      window.localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // Ignore storage failures.
    }
  }, []);

  const t = useCallback(
    (key: TranslationKey, vars?: TranslationVars) => {
      const dict = lang === 'es' ? ES : EN;
      let text = dict[key] ?? EN[key] ?? key;
      if (vars) {
        for (const [k, v] of Object.entries(vars)) {
          text = text.replaceAll(`{${k}}`, String(v));
        }
      }
      return text;
    },
    [lang],
  );

  return <I18nContext.Provider value={{ lang, setLang, t }}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18nContextValue {
  const ctx = useContext(I18nContext);
  if (!ctx) throw new Error('useI18n must be used inside I18nProvider');
  return ctx;
}
