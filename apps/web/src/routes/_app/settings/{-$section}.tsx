import { createFileRoute, redirect } from '@tanstack/react-router';

import { isSettingsSection } from '@/features/settings/section-id';

export const Route = createFileRoute('/_app/settings/{-$section}')({
  beforeLoad: ({ params }) => {
    const section = isSettingsSection(params.section)
      ? params.section
      : 'general';
    throw redirect({
      to: '/',
      search: { settings: section },
      mask: { to: '/settings/{-$section}', params: { section } },
      replace: true,
    });
  },
});
