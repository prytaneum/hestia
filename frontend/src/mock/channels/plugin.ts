/**
 * `plugin.*` — the three built-ins and one installed plugin that needs
 * `servers`, so turning `servers` off exercises the cascade confirm.
 */
import type { PluginInfo } from '@/api/types';

import { type ChannelHandlers, ok, str } from '../support';

const builtin = (id: string, name: string): PluginInfo => ({
  id,
  name,
  kind: 'builtin',
  source: 'builtin',
  version: '1.0.0-beta.3',
  state: 'enabled',
  requires: [],
  commands: [],
  optional: [],
});

let plugins: PluginInfo[] = [
  builtin('servers', 'Servers'),
  builtin('instances', 'Instances'),
  builtin('content', 'Content'),
  {
    id: 'restart-guard',
    name: 'Restart Guard',
    kind: 'wasm',
    source: 'repository',
    version: '0.3.1',
    state: 'enabled',
    requires: ['servers'],
    commands: [],
    optional: [],
  },
];

const find = (id: string): PluginInfo => {
  const plugin = plugins.find((candidate) => candidate.id === id);
  if (!plugin) {
    throw {
      code: 'not_found',
      message: `no plugin ${id}`,
      info: { kind: 'plugin_not_found', plugin: id },
    };
  }
  return plugin;
};

const set = (id: string, state: PluginInfo['state']): PluginInfo => {
  const next = { ...find(id), state };
  plugins = plugins.map((plugin) => (plugin.id === id ? next : plugin));
  return next;
};

const dependentsOf = (id: string): string[] =>
  plugins
    .filter(
      (plugin) => plugin.state === 'enabled' && plugin.requires.includes(id),
    )
    .map((plugin) => plugin.id);

export const channels: ChannelHandlers = {
  'plugin.list': () => plugins,
  'plugin.enable': (p) => set(str(p, 'id'), 'enabled'),
  'plugin.disable': (p) => {
    const id = str(p, 'id');
    const dependents = dependentsOf(id);
    if (dependents.length > 0 && !p.cascade) {
      throw {
        code: 'conflict',
        message: `plugin '${id}' is required by ${dependents.join(', ')}`,
        info: { kind: 'plugin_required', plugin: id, dependents },
      };
    }
    for (const dependent of dependents) set(dependent, 'disabled');
    return set(id, 'disabled');
  },
  'plugin.remove': (p) => {
    const id = str(p, 'id');
    if (find(id).kind === 'builtin') {
      throw {
        code: 'conflict',
        message: `plugin '${id}' is built in`,
        info: { kind: 'plugin_builtin', plugin: id },
      };
    }
    plugins = plugins.filter((plugin) => plugin.id !== id);
    return ok();
  },
};
