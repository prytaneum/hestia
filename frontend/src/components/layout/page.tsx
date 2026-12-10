import type { ReactNode, Ref } from 'react';

import { SearchInput } from '@/components/controls/search-input';
import { useSearch } from '@/components/layout/search-context';
import { anchor } from '@/features/onboarding';
import { m } from '@/paraglide/messages.js';

export function Page({
  title,
  subtitle,
  search,
  searchPlaceholder,
  tabs,
  actions,
  skeleton,
  loading = false,
  ref,
  children,
}: {
  ref?: Ref<HTMLDivElement>;
  title: ReactNode;
  subtitle?: ReactNode;
  tabs?: ReactNode;
  search?: boolean;
  searchPlaceholder?: string;
  actions?: ReactNode;
  skeleton?: ReactNode;
  loading?: boolean;
  children: ReactNode;
}) {
  return (
    <div ref={ref} className="flex h-full flex-col">
      <div className="flex items-center gap-3 border-b border-border px-5 py-3">
        <div className="min-w-0">
          <h1 className="truncate font-heading text-base font-semibold">
            {title}
          </h1>
          {subtitle && (
            <p className="truncate text-xs text-muted-foreground">{subtitle}</p>
          )}
        </div>
        {tabs}
        <div className="ml-auto flex items-center gap-2">
          {search && (
            <span {...anchor('page-search')}>
              <PageSearch
                placeholder={searchPlaceholder ?? m['app.search.placeholder']()}
              />
            </span>
          )}
          {actions && (
            <span
              className="flex items-center gap-2"
              {...anchor('page-actions')}
            >
              {actions}
            </span>
          )}
        </div>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto p-5">
        {loading && skeleton ? skeleton : children}
      </div>
    </div>
  );
}

function PageSearch({ placeholder }: { placeholder: string }) {
  const { query, setQuery } = useSearch();
  return (
    <SearchInput
      value={query}
      onChange={setQuery}
      placeholder={placeholder}
      className="w-56"
    />
  );
}

export function Section({
  title,
  count,
  action,
  className,
  children,
}: {
  title: string;
  count?: number;
  action?: ReactNode;
  className?: string;
  children: ReactNode;
}) {
  return (
    <section className={className}>
      <div className="mb-3 flex items-center gap-2">
        <h2 className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">
          {title}
        </h2>
        {count != null && (
          <span className="font-mono text-[11px] text-muted-foreground">
            {count}
          </span>
        )}
        {action && <div className="ml-auto">{action}</div>}
      </div>
      {children}
    </section>
  );
}

export function TabCount({ n }: { n: number }) {
  return (
    <span className="ml-1.5 font-mono text-[10px] text-muted-foreground">
      {n}
    </span>
  );
}

export function Stat({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex items-baseline justify-between gap-4 py-1.5">
      <span className="text-xs text-muted-foreground">{label}</span>
      <span className="text-right font-mono text-xs">{value}</span>
    </div>
  );
}
