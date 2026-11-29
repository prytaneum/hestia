import { useLocation } from '@tanstack/react-router';
import {
  createContext,
  type ReactNode,
  useContext,
  useMemo,
  useState,
} from 'react';

interface SearchState {
  query: string;
  setQuery: (value: string) => void;
}

const SearchCtx = createContext<SearchState | null>(null);

export function SearchProvider({ children }: { children: ReactNode }) {
  const [query, setQuery] = useState('');
  const { pathname } = useLocation();
  const section = pathname.split('/')[1] ?? '';
  const [owner, setOwner] = useState(section);
  if (owner !== section) {
    setOwner(section);
    setQuery('');
  }

  const value = useMemo(() => ({ query, setQuery }), [query]);

  return <SearchCtx.Provider value={value}>{children}</SearchCtx.Provider>;
}

export function useSearch(): SearchState {
  const ctx = useContext(SearchCtx);
  if (!ctx) throw new Error('useSearch must be used within SearchProvider');
  return ctx;
}
