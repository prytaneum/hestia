import {
  createContext,
  type ReactNode,
  useCallback,
  useContext,
  useMemo,
  useState,
} from 'react';

import { getLocale, type locales, setLocale } from '@/paraglide/runtime.js';

export type Locale = (typeof locales)[number];

interface LocaleContextValue {
  locale: Locale;
  changeLocale: (locale: Locale) => void;
}

const LocaleContext = createContext<LocaleContextValue | null>(null);

export function LocaleProvider({ children }: { children: ReactNode }) {
  const [locale, setLocaleState] = useState<Locale>(getLocale());

  const changeLocale = useCallback(
    (next: Locale) => {
      if (next === locale) return;
      setLocale(next, { reload: false });
      document.documentElement.lang = next;
      setLocaleState(next);
    },
    [locale],
  );

  const value = useMemo(
    () => ({ locale, changeLocale }),
    [locale, changeLocale],
  );

  return (
    <LocaleContext.Provider value={value}>
      <LocaleBoundary key={locale}>{children}</LocaleBoundary>
    </LocaleContext.Provider>
  );
}

function LocaleBoundary({ children }: { children: ReactNode }) {
  return children;
}

export function useLocale(): LocaleContextValue {
  const ctx = useContext(LocaleContext);
  if (!ctx) throw new Error('useLocale must be used within LocaleProvider');
  return ctx;
}
