import { z } from 'zod';

import {
  RESOURCE_PACK_POLICIES,
  type ResourcePackPolicy,
  type SavedServer,
} from '@/api/multiplayer';
import { m } from '@/paraglide/messages.js';

export const serverFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, { error: () => m['app.multiplayer.form.name_required']() }),
  address: z
    .string()
    .trim()
    .min(1, { error: () => m['app.multiplayer.form.address_required']() }),
  resourcePacks: z.enum(RESOURCE_PACK_POLICIES),
});

export type ServerFormValues = z.input<typeof serverFormSchema>;

export function serverFormValues(server: SavedServer | null): ServerFormValues {
  return {
    name: server?.name ?? '',
    address: server?.address ?? '',
    resourcePacks: server?.resourcePacks ?? 'prompt',
  };
}

const policyLabel: Record<ResourcePackPolicy, () => string> = {
  prompt: m['app.multiplayer.resource_packs.prompt'],
  enabled: m['app.multiplayer.resource_packs.enabled'],
  disabled: m['app.multiplayer.resource_packs.disabled'],
};

export function policyOptions() {
  return RESOURCE_PACK_POLICIES.map((value) => ({
    value,
    label: policyLabel[value](),
  }));
}
