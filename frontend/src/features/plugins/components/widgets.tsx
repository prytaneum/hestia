import { useState, useSyncExternalStore } from 'react';
import { Section } from '@/components/layout/page';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';
import { usePool } from '../frame/pool';
import { useContributions, usePluginPause } from '../hooks';
import type { EntryRef, WidgetContribution } from '../lib/registry';
import { PluginOrigin } from './mark';
import { PluginOff } from './off';
import { PluginRoot } from './root';

function Widget({
  widget,
  entry,
}: {
  widget: WidgetContribution;
  entry?: EntryRef;
}) {
  const { frames } = usePool();
  const ui = usePluginPause(widget.plugin);
  const live = useSyncExternalStore(
    frames.subscribe,
    () => frames.get(widget.plugin) !== undefined,
  );
  const [activated, setActivated] = useState(false);
  const kept = ui.keepLive.includes(widget.id);
  const started = live || activated;

  return (
    <section
      aria-label={widget.title}
      className="flex flex-col gap-3 border border-border p-3"
    >
      <div className="flex items-center justify-between gap-2">
        <PluginOrigin plugin={widget.plugin} />
        <span className="flex items-center gap-2 text-xs text-muted-foreground">
          {m['plugin.widget.keep']()}
          <Switch
            size="sm"
            aria-label={m['plugin.widget.keep']()}
            checked={kept}
            disabled={!ui.loaded}
            onCheckedChange={(on) => {
              ui.keep(widget.id, on);
              if (on) setActivated(true);
            }}
          />
        </span>
      </div>
      {started ? (
        <PluginRoot
          plugin={widget.plugin}
          kind="widget"
          id={widget.id}
          entry={entry ?? null}
        />
      ) : (
        <div className="space-y-2">
          <h3 className="text-sm font-medium">{widget.title}</h3>
          {kept && (
            <p className="text-xs text-muted-foreground">
              {m['plugin.widget.limit']()}
            </p>
          )}
          <Button
            variant="outline"
            size="sm"
            onClick={() => setActivated(true)}
          >
            {m['plugin.widget.show']()}
          </Button>
        </div>
      )}
    </section>
  );
}

export function PluginWidgets({ entry }: { entry?: EntryRef }) {
  const { widgets } = useContributions(entry);
  const { widgets: off } = useContributions(entry, 'disabled');
  if (widgets.length + off.length === 0) return null;
  return (
    <Section title={m['plugin.widget.title']()}>
      <div className="grid gap-3 sm:grid-cols-2">
        {widgets.map((widget) => (
          <Widget
            key={`${widget.plugin}/${widget.id}`}
            widget={widget}
            entry={entry}
          />
        ))}
        {off.map((widget) => (
          <section
            key={`${widget.plugin}/${widget.id}`}
            aria-label={widget.title}
            className="border border-border p-3"
          >
            <PluginOff plugin={widget.plugin} />
          </section>
        ))}
      </div>
    </Section>
  );
}
