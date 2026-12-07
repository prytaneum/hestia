export type PluginTabValue = `plugin:${string}/${string}`;

export const pluginTab = (plugin: string, page: string): PluginTabValue =>
  `plugin:${plugin}/${page}`;

export const isPluginTab = (tab: unknown): tab is PluginTabValue =>
  typeof tab === 'string' && /^plugin:[a-z0-9-]+\/[a-z0-9-]+$/.test(tab);
