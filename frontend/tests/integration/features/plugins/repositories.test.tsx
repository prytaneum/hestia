import { screen, waitFor, within } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { afterEach, describe, expect, it } from 'vitest';
import { RepositoriesPage } from '@/features/plugins';
import { m } from '@/paraglide/messages.js';
import { renderWithProviders, resetQueryCache } from '../../../support';

afterEach(resetQueryCache);

const LINKS: [string, string, string, string][] = [
  [
    'a link that carries its key',
    'https://mods.example/index.json#key=RWQexample',
    'mods',
    m['plugin.manager.repositories.add.verified'](),
  ],
  [
    'a bare URL, trusted on first use',
    'https://tools.example/index.json',
    'tools',
    m['plugin.manager.repositories.add.unverified'](),
  ],
];

describe('adding a repository', () => {
  it.each(LINKS)(
    'shows who signs it before trusting %s',
    async (_case, link, id, said) => {
      renderWithProviders(<RepositoriesPage />, { route: true });
      const [open] = await screen.findAllByRole('button', {
        name: m['plugin.manager.repositories.add.action'](),
      });
      await userEvent.click(open as HTMLElement);
      const dialog = await screen.findByRole('dialog');

      await userEvent.type(
        within(dialog).getByLabelText(
          m['plugin.manager.repositories.add.link'](),
        ),
        link,
      );
      await userEvent.click(
        within(dialog).getByRole('button', {
          name: m['plugin.manager.repositories.add.review'](),
        }),
      );

      expect(await within(dialog).findByText(said)).toBeDefined();
      expect(within(dialog).getByText(id)).toBeDefined();
      await userEvent.click(
        within(dialog).getByRole('button', {
          name: m['plugin.manager.repositories.add.trust'](),
        }),
      );

      await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
      expect(screen.getByText(id)).toBeDefined();
    },
  );
});
