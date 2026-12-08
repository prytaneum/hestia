import { screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { Sidebar } from '@/components/app-shell/sidebar';
import { m } from '@/paraglide/messages.js';
import { renderWithProviders, resetQueryCache } from '../../../support';

afterEach(resetQueryCache);

describe('the sidebar', () => {
  it("marks a plugin's page with the badge the daemon keeps for it", async () => {
    renderWithProviders(<Sidebar />, { route: true });

    const page = m['app.nav.contributed']({
      page: 'Restart log',
      plugin: 'Restart Guard',
    });
    const link = await screen.findByRole('link', {
      name: `${page}, ${m['app.nav.badge.count']({ count: 3 })}`,
    });

    expect(link.textContent).toContain('3');
  });
});
