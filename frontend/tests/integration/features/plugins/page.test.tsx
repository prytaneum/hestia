import { screen, waitFor, within } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { afterEach, describe, expect, it } from 'vitest';
import { PluginDetailPage, type PluginTab, PluginsPage } from '@/features/plugins';
import { m } from '@/paraglide/messages.js';
import { renderWithProviders, resetQueryCache } from '../../../support';

afterEach(resetQueryCache);

const detail = (tab: PluginTab) => (
  <PluginDetailPage id="restart-guard" tab={tab} onTabChange={() => {}} />
);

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

  it('draws the icon of every plugin that has one, built-ins included, and keeps the glyph for the rest', async () => {
    const { container } = renderWithProviders(<PluginsPage />, { route: true });
    await screen.findByRole('switch', { name: 'Restart Guard' });

    await waitFor(() => {
      const sources = [...container.querySelectorAll('img')].map(
        (icon) => icon.getAttribute('src') ?? '',
      );
      expect(sources).toHaveLength(4);
      expect(sources.filter((src) => src.startsWith('data:image/svg+xml'))).toHaveLength(3);
      expect(sources.filter((src) => src.startsWith('data:image/png'))).toHaveLength(1);
    });
    expect(
      screen.getByText(
        'Host Java and Bedrock servers that keep running when you close Hestia',
      ),
    ).toBeDefined();
  });

  it('shows the readme beside what the plugin needs and what needs it', async () => {
    renderWithProviders(detail('overview'), { route: true });

    expect(
      await screen.findByText(
        'Watches the servers you choose and restarts one that crashed.',
      ),
    ).toBeDefined();
    expect(screen.getByRole('link', { name: 'Servers' })).toBeDefined();
    expect(screen.getByRole('link', { name: 'Backup Plus' })).toBeDefined();
  });

  it('lists dangerous permissions first and turns an optional one off only after a warning', async () => {
    renderWithProviders(detail('permissions'), { route: true });
    const console = await screen.findByRole('switch', {
      name: 'Send commands to your servers',
    });
    const first = screen.getByText('Run programs on this computer');
    const safe = screen.getByText('Read files in your servers');
    expect(
      first.compareDocumentPosition(safe) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(screen.getByText(m['plugin.manager.grant.wrapper']())).toBeDefined();

    await userEvent.click(console);
    const dialog = await screen.findByRole('alertdialog');
    expect(console.getAttribute('aria-checked')).toBe('true');
    await userEvent.click(
      within(dialog).getByRole('button', {
        name: m['plugin.manager.grant.revoke.confirm'](),
      }),
    );
    await waitFor(() => expect(console.getAttribute('aria-checked')).toBe('false'));
  });

  it('picks the entries a plugin reaches, from the library lists', async () => {
    renderWithProviders(detail('permissions'), { route: true });
    const smp = await screen.findByRole('checkbox', { name: 'SMP' });
    const creative = await screen.findByRole('checkbox', { name: 'Creative' });
    expect(smp.getAttribute('aria-checked')).toBe('true');

    await userEvent.click(creative);
    await waitFor(() => expect(creative.getAttribute('aria-checked')).toBe('true'));

    await userEvent.click(
      screen.getByRole('button', { name: m['plugin.manager.grant.entries.all']() }),
    );
    await waitFor(() => expect(screen.queryByRole('checkbox', { name: 'SMP' })).toBeNull());

    await userEvent.click(
      screen.getByRole('button', { name: m['plugin.manager.grant.entries.list']() }),
    );
    const again = await screen.findByRole('checkbox', { name: 'SMP' });
    await userEvent.click(again);
    await waitFor(() => expect(again.getAttribute('aria-checked')).toBe('true'));
    await userEvent.click(again);
    await waitFor(() => expect(again.getAttribute('aria-checked')).toBe('false'));
    expect(screen.getByRole('checkbox', { name: 'Creative' })).toBeDefined();
  });

  it('shows the refusal inline when a plugin another one depends on is removed', async () => {
    renderWithProviders(detail('overview'), { route: true });
    const remove = m['plugin.manager.remove.action']();

    await userEvent.click(await screen.findByRole('button', { name: remove }));
    const dialog = await screen.findByRole('alertdialog');
    await userEvent.click(within(dialog).getByRole('button', { name: remove }));

    expect((await screen.findByRole('alert')).textContent).toMatch(
      /backup-plus/,
    );
  });
});
