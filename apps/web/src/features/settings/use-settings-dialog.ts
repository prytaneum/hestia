import { getRouteApi, useNavigate } from '@tanstack/react-router';

import type { SettingsSectionId } from './section-id';

const appRoute = getRouteApi('/_app');

export function useSettingsDialog() {
  const section = appRoute.useSearch({ select: (search) => search.settings });
  const navigate = useNavigate();

  const open = (next: SettingsSectionId = 'general') =>
    navigate({
      to: '.',
      search: (prev) => ({ ...prev, settings: next }),
      mask: { to: '/settings/{-$section}', params: { section: next } },
      replace: section !== undefined,
    });

  const close = () =>
    navigate({
      to: '.',
      search: ({ settings: _, ...rest }) => rest,
    });

  return { section, open, close };
}
