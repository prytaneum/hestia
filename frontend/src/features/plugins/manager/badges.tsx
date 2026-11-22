import type { PluginInfo, PluginState } from '@/api';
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

const SOURCE = {
  dev: m['plugin.manager.source.dev'],
  repository: m['plugin.manager.source.repository'],
} as const;

export function PluginBadges({ plugin }: { plugin: PluginInfo }) {
  const state = STATE[plugin.state];
  return (
    <>
      <Badge variant="secondary">
        {plugin.kind === 'builtin'
          ? m['plugin.manager.kind.builtin']()
          : m['plugin.manager.kind.wasm']()}
      </Badge>
      {plugin.source !== 'builtin' && (
        <Badge variant="outline">{SOURCE[plugin.source]()}</Badge>
      )}
      <Badge variant="outline" className="font-mono">
        {plugin.version}
      </Badge>
      <Badge
        variant={state.tone === 'warn' ? 'destructive' : 'secondary'}
        className="gap-1.5"
      >
        <StatusDot tone={state.tone} />
        {state.label()}
      </Badge>
    </>
  );
}
