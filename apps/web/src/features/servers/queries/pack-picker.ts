import { useState } from 'react';

import type { InstallRequest, Project } from '@/api/content';
import { dialogApi } from '@/api/native/dialog';
import { kindFilters } from '@/features/content';
import { m } from '@/paraglide/messages.js';

import type { PackChoice } from '../model/pack';
import { useChoosePack } from './pack';

export interface PackPicker {
  catalog: string | null;
  isBrowsing: boolean;
  isPending: boolean;
  choosing: InstallRequest | undefined;
  setBrowsing: (browsing: boolean) => void;
  choose: (source: Project | string) => void;
  pickFile: () => Promise<void>;
}

export function usePackPicker(
  catalog: string | null,
  onPick: (pack: PackChoice) => void,
): PackPicker {
  const [isBrowsing, setBrowsing] = useState(false);
  const { mutate, isPending, variables } = useChoosePack(catalog);
  const choose = (source: Project | string) =>
    mutate(source, {
      onSuccess: (pack) => {
        if (!pack) return;
        setBrowsing(false);
        onPick(pack);
      },
    });

  return {
    catalog,
    isBrowsing,
    isPending,
    choosing:
      isPending && typeof variables === 'object'
        ? { provider: variables.provider, projectId: variables.id }
        : undefined,
    setBrowsing,
    choose,
    pickFile: async () => {
      const path = await dialogApi.pickFile(
        m['app.content.pack.import_picker_title'](),
        kindFilters.modpack,
      );
      if (path) choose(path);
    },
  };
}
