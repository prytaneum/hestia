import type { GeneratedIcon } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

export interface IconOption {
  id: string;
  label: () => string;
}

export const ICON_BACKGROUNDS: readonly IconOption[] = [
  { id: 'rose', label: m['app.instances.icon.background.rose'] },
  { id: 'orange', label: m['app.instances.icon.background.orange'] },
  { id: 'yellow', label: m['app.instances.icon.background.yellow'] },
  { id: 'lime', label: m['app.instances.icon.background.lime'] },
  { id: 'green', label: m['app.instances.icon.background.green'] },
  { id: 'purple', label: m['app.instances.icon.background.purple'] },
  { id: 'blue', label: m['app.instances.icon.background.blue'] },
  { id: 'lavender', label: m['app.instances.icon.background.lavender'] },
  { id: 'pink', label: m['app.instances.icon.background.pink'] },
  { id: 'light_gray', label: m['app.instances.icon.background.light_gray'] },
  { id: 'gray', label: m['app.instances.icon.background.gray'] },
  { id: 'dark_gray', label: m['app.instances.icon.background.dark_gray'] },
];

const BLOCKS: readonly IconOption[] = [
  { id: 'grass_block', label: m['app.instances.icon.symbol.grass_block'] },
  {
    id: 'crafting_table',
    label: m['app.instances.icon.symbol.crafting_table'],
  },
  { id: 'furnace', label: m['app.instances.icon.symbol.furnace'] },
  { id: 'chest', label: m['app.instances.icon.symbol.chest'] },
  { id: 'ender_chest', label: m['app.instances.icon.symbol.ender_chest'] },
  { id: 'bookshelf', label: m['app.instances.icon.symbol.bookshelf'] },
  {
    id: 'enchanting_table',
    label: m['app.instances.icon.symbol.enchanting_table'],
  },
  {
    id: 'redstone_block',
    label: m['app.instances.icon.symbol.redstone_block'],
  },
  { id: 'sticky_piston', label: m['app.instances.icon.symbol.sticky_piston'] },
  { id: 'tnt', label: m['app.instances.icon.symbol.tnt'] },
  { id: 'command_block', label: m['app.instances.icon.symbol.command_block'] },
  { id: 'sculk_sensor', label: m['app.instances.icon.symbol.sculk_sensor'] },
  { id: 'beacon', label: m['app.instances.icon.symbol.beacon'] },
  { id: 'slime_block', label: m['app.instances.icon.symbol.slime_block'] },
  { id: 'campfire', label: m['app.instances.icon.symbol.campfire'] },
  { id: 'lantern', label: m['app.instances.icon.symbol.lantern'] },
];

const ITEMS_AND_MOBS: readonly IconOption[] = [
  { id: 'pickaxe', label: m['app.instances.icon.symbol.pickaxe'] },
  { id: 'sword', label: m['app.instances.icon.symbol.sword'] },
  { id: 'cake', label: m['app.instances.icon.symbol.cake'] },
  { id: 'zombie', label: m['app.instances.icon.symbol.zombie'] },
  { id: 'creeper', label: m['app.instances.icon.symbol.creeper'] },
  { id: 'skeleton', label: m['app.instances.icon.symbol.skeleton'] },
  { id: 'ender_dragon', label: m['app.instances.icon.symbol.ender_dragon'] },
];

const LOADERS: readonly IconOption[] = [
  { id: 'fabric', label: () => 'Fabric' },
  { id: 'forge', label: () => 'Forge' },
  { id: 'neoforge', label: () => 'NeoForge' },
  { id: 'quilt', label: () => 'Quilt' },
];

export const SYMBOL_GROUPS = [
  {
    id: 'blocks',
    label: m['app.instances.icon.group.blocks'],
    symbols: BLOCKS,
  },
  {
    id: 'items_and_mobs',
    label: m['app.instances.icon.group.items_and_mobs'],
    symbols: ITEMS_AND_MOBS,
  },
  {
    id: 'loaders',
    label: m['app.instances.icon.group.loaders'],
    symbols: LOADERS,
  },
];

const RANDOM_SYMBOLS = [...BLOCKS, ...ITEMS_AND_MOBS];

const SYMBOL_IDS = new Set([...RANDOM_SYMBOLS, ...LOADERS].map(({ id }) => id));

const LOW_CONTRAST: Record<string, readonly string[] | undefined> = {
  lime: ['slime_block'],
  green: ['slime_block'],
  rose: ['redstone_block', 'tnt'],
};

export function symbolUrl(symbol: string): string | undefined {
  return SYMBOL_IDS.has(symbol) ? `/instance-icons/${symbol}.webp` : undefined;
}

export function backgroundStyle(background: string) {
  return { backgroundImage: `var(--icon-${background.replaceAll('_', '-')})` };
}

export function randomIcon(current?: GeneratedIcon): GeneratedIcon {
  const combinations = ICON_BACKGROUNDS.flatMap((background) =>
    RANDOM_SYMBOLS.filter(
      (symbol) =>
        background.id !== current?.background &&
        symbol.id !== current?.symbol &&
        !LOW_CONTRAST[background.id]?.includes(symbol.id),
    ).map((symbol) => ({ background: background.id, symbol: symbol.id })),
  );
  const index = Math.floor(Math.random() * combinations.length);
  return { kind: 'generated', ...combinations[index] };
}
