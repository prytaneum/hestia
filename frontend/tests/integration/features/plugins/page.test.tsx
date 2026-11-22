import { screen, waitFor, within } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { afterEach, describe, expect, it } from 'vitest';
import { PluginDetailPage, PluginsPage } from '@/features/plugins';
import { m } from '@/paraglide/messages.js';
import { renderWithProviders, resetQueryCache } from '../../../support';

afterEach(resetQueryCache);

describe('the plugins page', () => {
  it('turns off a plugin and what needs it only after the dependents are confirmed', async () => {
    renderWithProviders(<PluginsPage />, { route: true });
    const servers = await screen.findByRole('switch', { name: 'Servers' });
    const guard = await screen.findByRole('switch', { name: 'Restart Guard' });

    await userEvent.click(servers);

    const dialog = await screen.findByRole('alertdialog');
    expect(within(dialog).getByText(/Restart Guard/)).toBeDefined();
    expect(servers.getAttribute('aria-checked')).toBe('true');

    await userEvent.click(
      within(dialog).getByRole('button', {
        name: m['plugin.manager.cascade.confirm'](),
      }),
    );

    await waitFor(() => {
      expect(servers.getAttribute('aria-checked')).toBe('false');
      expect(guard.getAttribute('aria-checked')).toBe('false');
    });
    expect(screen.queryByRole('alert')).toBeNull();
  });

  it('shows the refusal inline when a plugin another one depends on is removed', async () => {
    renderWithProviders(<PluginDetailPage id="restart-guard" />, {
      route: true,
    });
    const remove = m['plugin.manager.remove.action']();

    await userEvent.click(await screen.findByRole('button', { name: remove }));
    const dialog = await screen.findByRole('alertdialog');
    await userEvent.click(within(dialog).getByRole('button', { name: remove }));

    expect((await screen.findByRole('alert')).textContent).toMatch(
      /backup-plus/,
    );
  });
});
