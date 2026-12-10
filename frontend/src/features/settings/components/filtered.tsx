import { createContext, type ReactNode, useContext } from 'react';

import { SettingGroup } from '@/components/controls/setting-controls';
import type { SettingsGroup, SettingsMatch } from '@/features/settings/lib';

const MatchCtx = createContext<SettingsMatch | null>(null);

export function SettingsFilter({
  match,
  children,
}: {
  match: SettingsMatch | null;
  children: ReactNode;
}) {
  return <MatchCtx.Provider value={match}>{children}</MatchCtx.Provider>;
}

export function useFiltering(): boolean {
  return useContext(MatchCtx) !== null;
}

export function Setting({ id, children }: { id: string; children: ReactNode }) {
  const match = useContext(MatchCtx);
  if (match && !match.ids.has(id)) return null;
  return children;
}

export function SettingsSection({
  group,
  legend,
  description,
  children,
}: {
  group: SettingsGroup;
  legend: string;
  description?: ReactNode;
  children: ReactNode;
}) {
  const match = useContext(MatchCtx);
  if (match && !match.groups.has(group)) return null;
  return (
    <SettingGroup legend={legend} description={description}>
      {children}
    </SettingGroup>
  );
}
