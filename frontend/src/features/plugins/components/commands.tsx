import { PlayIcon } from '@phosphor-icons/react';
import { useState } from 'react';
import type { ArgSpec, CommandSpec, PluginInfo } from '@/api';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Progress } from '@/components/ui/progress';
import { Switch } from '@/components/ui/switch';
import { CancelJobButton } from '@/features/shared/entry/components/job-chip';
import { m } from '@/paraglide/messages.js';
import { jobTitle, useJobDisplay, useJobMutation } from '@/queries/jobs';
import { pluginMutations } from '@/queries/plugin';
import { type CommandDraft, commandArgs } from '../lib';

export function PluginCommands({ plugin }: { plugin: PluginInfo }) {
  return (
    <section className="max-w-xl space-y-2">
      <h2 className="font-heading text-xs font-semibold">
        {m['plugin.manager.commands.title']()}
      </h2>
      <div className="divide-y divide-border border border-border">
        {plugin.commands.map((command) => (
          <CommandForm key={command.name} plugin={plugin} command={command} />
        ))}
      </div>
    </section>
  );
}

function CommandForm({
  plugin,
  command,
}: {
  plugin: PluginInfo;
  command: CommandSpec;
}) {
  const run = useJobMutation(pluginMutations.run(plugin.id));
  const [draft, setDraft] = useState<CommandDraft>({});
  const { job, progress } = run;
  const running = job?.status === 'running';
  useJobDisplay(job, running);
  const args = commandArgs(command, draft);
  const percent =
    progress && progress.total > 0
      ? Math.round((progress.current / progress.total) * 100)
      : null;

  return (
    <form
      className="space-y-3 p-3"
      onSubmit={(event) => {
        event.preventDefault();
        if (args === undefined || running) return;
        run.mutate({ command: command.name, args });
      }}
    >
      <div className="space-y-0.5">
        <p className="font-mono text-sm font-medium">{command.name}</p>
        {command.summary && (
          <p className="text-xs text-muted-foreground">{command.summary}</p>
        )}
      </div>
      {command.args.map((arg) => (
        <ArgField
          key={arg.name}
          id={`${plugin.id}-${command.name}-${arg.name}`}
          arg={arg}
          value={draft[arg.name]}
          disabled={running}
          onChange={(value) =>
            setDraft((current) => ({ ...current, [arg.name]: value }))
          }
        />
      ))}
      <div className="flex items-center gap-3">
        <Button
          type="submit"
          size="sm"
          disabled={args === undefined || running || plugin.state !== 'enabled'}
        >
          <PlayIcon aria-hidden />
          {m['plugin.manager.commands.run']()}
        </Button>
        {running && job && (
          <div className="flex min-w-0 flex-1 items-center gap-2">
            <Progress
              value={percent}
              className="min-w-0 flex-1"
              aria-label={jobTitle(job)}
            />
            {progress?.message && (
              <span className="truncate text-xs text-muted-foreground">
                {progress.message}
              </span>
            )}
            <CancelJobButton job={job} title={jobTitle(job)} />
          </div>
        )}
        {job && !running && job.status !== 'failed' && (
          <p role="status" className="text-xs text-muted-foreground">
            {job.status === 'done'
              ? m['plugin.manager.commands.done']()
              : m['plugin.manager.commands.stopped']()}
          </p>
        )}
      </div>
    </form>
  );
}

function ArgField({
  id,
  arg,
  value,
  disabled,
  onChange,
}: {
  id: string;
  arg: ArgSpec;
  value: string | boolean | undefined;
  disabled: boolean;
  onChange: (value: string | boolean) => void;
}) {
  const label = arg.required
    ? arg.name
    : `${arg.name} ${m['plugin.manager.commands.optional']()}`;

  if (arg.kind === 'boolean') {
    return (
      <div className="flex items-center gap-2">
        <Switch
          id={id}
          size="sm"
          checked={value === true}
          disabled={disabled}
          onCheckedChange={onChange}
        />
        <Label htmlFor={id}>{label}</Label>
        {arg.summary && (
          <span className="text-xs text-muted-foreground">{arg.summary}</span>
        )}
      </div>
    );
  }

  return (
    <div className="space-y-1">
      <Label htmlFor={id}>{label}</Label>
      <Input
        id={id}
        value={typeof value === 'string' ? value : ''}
        inputMode={arg.kind === 'integer' ? 'numeric' : undefined}
        disabled={disabled}
        aria-required={arg.required}
        onChange={(event) => onChange(event.target.value)}
      />
      {arg.summary && (
        <p className="text-xs text-muted-foreground">{arg.summary}</p>
      )}
    </div>
  );
}
