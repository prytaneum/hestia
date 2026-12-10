import { screen, waitFor } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { PluginDetailPage } from '@/features/plugins';
import { channels } from '@/mock/channels';
import { m } from '@/paraglide/messages.js';
import { queryClient } from '@/queries/core/client';
import { renderWithProviders, resetQueryCache } from '../../../support';

afterEach(() => {
  vi.restoreAllMocks();
  resetQueryCache();
});

describe('the plugin detail page', () => {
  it('stores a secret without keeping its value anywhere in the cache', async () => {
    renderWithProviders(
      <PluginDetailPage
        id="restart-guard"
        tab="permissions"
        onTabChange={() => {}}
      />,
      { route: true },
    );
    const key = await screen.findByLabelText(m['plugin.manager.secrets.key']());
    const value = screen.getByLabelText(
      m['plugin.manager.secrets.value'](),
    ) as HTMLInputElement;
    expect(value.type).toBe('password');

    const save = screen.getByRole('button', { name: m['app.action.save']() });
    const sentinelCached = () =>
      JSON.stringify(queryClient.getMutationCache().getAll()).includes(
        'hunter2-sentinel',
      );

    await userEvent.type(key, 'forbidden');
    await userEvent.type(value, 'hunter2-sentinel');
    await userEvent.click(save);

    await screen.findByRole('alert');
    await waitFor(() => expect(value.value).toBe(''));
    expect(sentinelCached()).toBe(false);

    await userEvent.clear(key);
    await userEvent.type(key, 'token');
    await userEvent.type(value, 'hunter2-sentinel');
    await userEvent.click(save);

    await waitFor(() => expect(value.value).toBe(''));
    expect(sentinelCached()).toBe(false);
    await waitFor(() => expect(screen.queryByRole('alert')).toBeNull());
  });

  it('runs a command from its arguments, with progress, and offers Run only once they are valid', async () => {
    const runChannel = vi.spyOn(channels, 'plugin.run');
    renderWithProviders(
      <PluginDetailPage
        id="restart-guard"
        tab="commands"
        onTabChange={() => {}}
      />,
      { route: true },
    );
    const run = await screen.findByRole('button', {
      name: m['plugin.manager.commands.run'](),
    });
    expect((run as HTMLButtonElement).disabled).toBe(true);

    await userEvent.type(screen.getByLabelText('server'), 'smp');
    await userEvent.type(screen.getByLabelText(/attempts/), '1e3');
    expect((run as HTMLButtonElement).disabled).toBe(true);
    await userEvent.clear(screen.getByLabelText(/attempts/));
    await userEvent.type(screen.getByLabelText(/attempts/), '2');
    expect((run as HTMLButtonElement).disabled).toBe(false);

    await userEvent.click(run);
    await screen.findByRole('progressbar');
    expect(runChannel).toHaveBeenCalledOnce();
    const sent = runChannel.mock.calls[0]?.[0] as { args: string };
    expect(JSON.parse(sent.args)).toEqual({ server: 'smp', attempts: 2 });

    await userEvent.click(await screen.findByRole('button', { name: /Cancel/ }));
    await screen.findByText(m['plugin.manager.commands.stopped']());
  });
});
