import type { GeneratedIcon } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

export interface IconOption {
  id: string;
  label: () => string;
}

export const ICON_BACKGROUNDS: readonly IconOption[] = [
  { id: 'rose', label: m['app.icon.background.rose'] },
  { id: 'orange', label: m['app.icon.background.orange'] },
  { id: 'yellow', label: m['app.icon.background.yellow'] },
  { id: 'lime', label: m['app.icon.background.lime'] },
  { id: 'green', label: m['app.icon.background.green'] },
  { id: 'purple', label: m['app.icon.background.purple'] },
  { id: 'blue', label: m['app.icon.background.blue'] },
  { id: 'lavender', label: m['app.icon.background.lavender'] },
  { id: 'pink', label: m['app.icon.background.pink'] },
  { id: 'light_gray', label: m['app.icon.background.light_gray'] },
  { id: 'gray', label: m['app.icon.background.gray'] },
  { id: 'dark_gray', label: m['app.icon.background.dark_gray'] },
];

const BLOCKS: readonly IconOption[] = [
  { id: 'grass_block', label: m['app.icon.symbol.grass_block'] },
  {
    id: 'crafting_table',
    label: m['app.icon.symbol.crafting_table'],
  },
  { id: 'furnace', label: m['app.icon.symbol.furnace'] },
  { id: 'chest', label: m['app.icon.symbol.chest'] },
  { id: 'ender_chest', label: m['app.icon.symbol.ender_chest'] },
  { id: 'bookshelf', label: m['app.icon.symbol.bookshelf'] },
  {
    id: 'enchanting_table',
    label: m['app.icon.symbol.enchanting_table'],
  },
  {
    id: 'redstone_block',
    label: m['app.icon.symbol.redstone_block'],
  },
  { id: 'sticky_piston', label: m['app.icon.symbol.sticky_piston'] },
  { id: 'tnt', label: m['app.icon.symbol.tnt'] },
  { id: 'command_block', label: m['app.icon.symbol.command_block'] },
  { id: 'sculk_sensor', label: m['app.icon.symbol.sculk_sensor'] },
  { id: 'beacon', label: m['app.icon.symbol.beacon'] },
  { id: 'slime_block', label: m['app.icon.symbol.slime_block'] },
  { id: 'campfire', label: m['app.icon.symbol.campfire'] },
  { id: 'lantern', label: m['app.icon.symbol.lantern'] },
];

const ITEMS_AND_MOBS: readonly IconOption[] = [
  { id: 'pickaxe', label: m['app.icon.symbol.pickaxe'] },
  { id: 'sword', label: m['app.icon.symbol.sword'] },
  { id: 'cake', label: m['app.icon.symbol.cake'] },
  { id: 'zombie', label: m['app.icon.symbol.zombie'] },
  { id: 'creeper', label: m['app.icon.symbol.creeper'] },
  { id: 'skeleton', label: m['app.icon.symbol.skeleton'] },
  { id: 'ender_dragon', label: m['app.icon.symbol.ender_dragon'] },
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
    label: m['app.icon.group.blocks'],
    symbols: BLOCKS,
  },
  {
    id: 'items_and_mobs',
    label: m['app.icon.group.items_and_mobs'],
    symbols: ITEMS_AND_MOBS,
  },
  {
    id: 'loaders',
    label: m['app.icon.group.loaders'],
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
  return { backgroundImage: `var(${backgroundVariable(background)})` };
}

export function backgroundVariable(background: string): string {
  return `--icon-${background.replaceAll('_', '-')}`;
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
