import { errorMessage } from '@/api';
import { Button } from '@/components/ui/button';
import {
  DropdownMenuItem,
  DropdownMenuSeparator,
} from '@/components/ui/dropdown-menu';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';
import { useJobMutation } from '@/queries/jobs';
import { pluginMutations, usePlugins } from '@/queries/plugin';
import { usePool } from '../frame/pool';
import { useContributions, usePluginPause } from '../hooks';
import { iconNamed } from '../lib';
import type { ActionContribution, EntryRef } from '../lib/registry';

function useAction(action: ActionContribution, entry?: EntryRef) {
  const pool = usePool();
  const { list } = usePlugins();
  const info = list?.find((candidate) => candidate.id === action.plugin);
  const run = useJobMutation(pluginMutations.run(action.plugin));
  const ui = usePluginPause(action.plugin);
  const name = info?.name || action.plugin;

  const failed = (reason: string) =>
    notify.error(
      m['plugin.action.failed']({ plugin: name, action: action.title }),
      {
        description: reason,
      },
    );

  async function handle() {
    const frame = pool.frames.start(action.plugin, true);
    const receiver = frame && pool.receiverOf(frame, action.plugin);
    if (!receiver) return failed(m['plugin.ui.blocked']());
    if (ui.paused || frame.watchdog.phase === 'paused') {
      return failed(m['plugin.ui.paused']({ plugin: name }));
    }
    if (frame.unavailable) {
      return failed(m['plugin.ui.failed']({ plugin: name }));
    }
    try {
      await receiver.act(action.id, entry ?? null);
    } catch (error) {
      failed(error instanceof Error ? error.message : errorMessage(error));
    }
  }

  return {
    Glyph: iconNamed(action.icon),
    pending: run.isPending,
    start() {
      if (!action.command) return void handle();
      const wanted =
        entry &&
        info?.commands
          .find((command) => command.name === action.command)
          ?.args.some((arg) => arg.name === entry.kind);
      run.mutate({
        command: action.command,
        args: JSON.stringify(wanted && entry ? { [entry.kind]: entry.id } : {}),
      });
    },
  };
}

function ActionButton({
  action,
  entry,
}: {
  action: ActionContribution;
  entry?: EntryRef;
}) {
  const { Glyph, pending, start } = useAction(action, entry);
  return (
    <Button
      variant="outline"
      size="sm"
      data-icon={Glyph ? 'inline-start' : undefined}
      disabled={pending}
      onClick={start}
    >
      {Glyph && <Glyph weight="bold" aria-hidden />}
      {action.title}
    </Button>
  );
}

function ActionItem({
  action,
  entry,
}: {
  action: ActionContribution;
  entry?: EntryRef;
}) {
  const { Glyph, pending, start } = useAction(action, entry);
  return (
    <DropdownMenuItem disabled={pending} onClick={start}>
      {Glyph && <Glyph aria-hidden />}
      {action.title}
    </DropdownMenuItem>
  );
}

const keyOf = (action: ActionContribution) => `${action.plugin}/${action.id}`;

export function PluginActionButtons({ entry }: { entry?: EntryRef }) {
  const { actions } = useContributions(entry);
  return actions.map((action) => (
    <ActionButton key={keyOf(action)} action={action} entry={entry} />
  ));
}

export function PluginActionItems({ entry }: { entry: EntryRef }) {
  const { actions } = useContributions(entry);
  if (actions.length === 0) return null;
  return (
    <>
      <DropdownMenuSeparator />
      {actions.map((action) => (
        <ActionItem key={keyOf(action)} action={action} entry={entry} />
      ))}
    </>
  );
}
