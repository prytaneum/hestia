import type { PluginInfo, PluginSource, PluginState } from '@/api';
import { Badge } from '@/components/ui/badge';
import { StatusDot } from '@/components/ui/status-dot';
import { m } from '@/paraglide/messages.js';

const STATE = {
  enabled: { tone: 'on', label: m['plugin.manager.state.enabled'] },
  disabled: { tone: 'off', label: m['plugin.manager.state.disabled'] },
  failed: { tone: 'warn', label: m['plugin.manager.state.failed'] },
  missing_dependency: {
    tone: 'warn',
    label: m['plugin.manager.state.missing_dependency'],
  },
} as const satisfies Record<
  PluginState,
  { tone: 'on' | 'warn' | 'off'; label: () => string }
>;

const ORIGIN = {
  builtin: m['plugin.manager.source.builtin'],
  dev: m['plugin.manager.source.dev'],
  repository: m['plugin.manager.source.repository'],
} as const satisfies Record<PluginSource, () => string>;

export const originLabel = (source: PluginSource) => ORIGIN[source]();

export const isTroubled = (state: PluginState) => STATE[state].tone === 'warn';

export function PluginStateBadge({ state }: { state: PluginState }) {
  const shown = STATE[state];
  return (
    <Badge
      variant={shown.tone === 'warn' ? 'destructive' : 'secondary'}
      className="gap-1.5"
    >
      <StatusDot tone={shown.tone} />
      {shown.label()}
    </Badge>
  );
}

export function PluginBadges({ plugin }: { plugin: PluginInfo }) {
  return (
    <>
      <Badge variant="secondary">{originLabel(plugin.source)}</Badge>
      <Badge variant="outline" className="font-mono">
        {plugin.version}
      </Badge>
      <PluginStateBadge state={plugin.state} />
    </>
  );
}
