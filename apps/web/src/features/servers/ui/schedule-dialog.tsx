import { cn } from 'cn';
import { useId, useState } from 'react';

import type { ServerRef, Task } from '@/api/server';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { ErrorText } from '@/components/error-text';
import { OptionSelect } from '@/components/option-select';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { errorMessage } from '@/lib/errors';
import { formatDuration } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  type ActionKind,
  actionLabel,
  describeRuns,
  type IntervalUnit,
  isComplete,
  isForeign,
  type Repeat,
  type TaskDraft,
  toAction,
  toDraft,
  toSchedule,
  WEEKDAYS,
  type Weekday,
  weekdayLabel,
} from '../model/schedule';
import {
  useRemoveTask,
  useSaveTask,
  useSchedulePreview,
} from '../queries/tasks';
import { useTaskDialog } from '../store';

const ACTIONS: ActionKind[] = ['backup', 'restart', 'stop', 'start', 'command'];
const WARNINGS = [0, 1, 5, 10, 15, 30];

const repeatLabel: Record<Repeat, () => string> = {
  daily: m['app.servers.schedule.repeat_daily'],
  weekly: m['app.servers.schedule.repeat_weekly'],
  interval: m['app.servers.schedule.repeat_interval'],
  cron: m['app.servers.schedule.repeat_cron'],
};

const unitLabel: Record<IntervalUnit, () => string> = {
  minutes: m['app.servers.schedule.unit.minutes'],
  hours: m['app.servers.schedule.unit.hours'],
  days: m['app.servers.schedule.unit.days'],
};

interface FieldsProps {
  draft: TaskDraft;
  onChange: (change: Partial<TaskDraft>) => void;
}

export function TaskDialogs() {
  const { server } = useTaskDialog();
  if (!server) return null;
  return (
    <>
      <TaskDialog server={server} />
      <RemoveTaskDialog server={server} />
    </>
  );
}

function TaskDialog({ server }: { server: ServerRef }) {
  const { dialog, task, close } = useTaskDialog();

  return (
    <Dialog open={dialog === 'edit'} onOpenChange={(next) => !next && close()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {task
              ? m['app.servers.schedule.edit_title']()
              : m['app.servers.schedule.new_title']()}
          </DialogTitle>
        </DialogHeader>
        <TaskForm server={server} task={task} onDone={close} />
      </DialogContent>
    </Dialog>
  );
}

function TaskForm({
  server,
  task,
  onDone,
}: {
  server: ServerRef;
  task: Task | null;
  onDone: () => void;
}) {
  const [draft, setDraft] = useState(() => toDraft(task));
  const save = useSaveTask(server);
  const schedule = toSchedule(draft);
  const preview = useSchedulePreview(server.remote, draft);
  const ready =
    schedule !== null &&
    isComplete(draft) &&
    !preview.isError &&
    !save.isPending;
  const fields: FieldsProps = {
    draft,
    onChange: (change) => setDraft((current) => ({ ...current, ...change })),
  };

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        if (!ready) return;
        save.mutate(
          { id: task?.id ?? null, task: { action: toAction(draft), schedule } },
          { onSuccess: onDone },
        );
      }}
    >
      <ActionFields {...fields} />
      <TimingFields {...fields} />
      <Upcoming
        draft={draft}
        runs={schedule && preview.data}
        error={schedule && preview.error}
      />
      <OptionFields {...fields} />
      <ErrorText error={save.error} />
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="outline" />}>
          {m['app.action.cancel']()}
        </DialogClose>
        <Button type="submit" disabled={!ready}>
          {task ? m['app.action.save']() : m['app.servers.schedule.submit']()}
        </Button>
      </DialogFooter>
    </form>
  );
}

function ActionFields({ draft, onChange }: FieldsProps) {
  const id = useId();
  return (
    <>
      <Field>
        <FieldLabel htmlFor={id}>
          {m['app.servers.schedule.action_label']()}
        </FieldLabel>
        <OptionSelect
          id={id}
          className="w-full"
          value={draft.kind}
          options={ACTIONS.map((value) => ({
            value,
            label: actionLabel[value](),
          }))}
          onChange={(kind) => onChange({ kind })}
        />
      </Field>
      {draft.kind === 'command' && (
        <Field>
          <FieldLabel htmlFor={`${id}-command`}>
            {m['app.servers.schedule.command_label']()}
          </FieldLabel>
          <Input
            id={`${id}-command`}
            className="font-mono"
            placeholder={m['app.servers.schedule.command_placeholder']()}
            value={draft.command}
            onChange={(event) => onChange({ command: event.target.value })}
          />
        </Field>
      )}
    </>
  );
}

function TimingFields({ draft, onChange }: FieldsProps) {
  const id = useId();
  const { repeat } = draft;
  return (
    <>
      <div className="grid grid-cols-2 gap-3">
        <Field>
          <FieldLabel htmlFor={id}>
            {m['app.servers.schedule.repeat']()}
          </FieldLabel>
          <OptionSelect
            id={id}
            className="w-full"
            value={repeat}
            options={Object.entries(repeatLabel).map(([value, label]) => ({
              value: value as Repeat,
              label: label(),
            }))}
            onChange={(next) => onChange({ repeat: next })}
          />
        </Field>
        {(repeat === 'daily' || repeat === 'weekly') && (
          <Field>
            <FieldLabel htmlFor={`${id}-time`}>
              {m['app.servers.schedule.time']()}
            </FieldLabel>
            <Input
              id={`${id}-time`}
              type="time"
              className="font-mono"
              value={draft.time}
              onChange={(event) => onChange({ time: event.target.value })}
            />
          </Field>
        )}
        {repeat === 'interval' && (
          <Field>
            <FieldLabel htmlFor={`${id}-every`}>
              {m['app.servers.schedule.interval']()}
            </FieldLabel>
            <div className="flex gap-2">
              <CountInput
                id={`${id}-every`}
                className="w-14"
                value={draft.every}
                onChange={(every) => onChange({ every })}
              />
              <OptionSelect
                className="min-w-0 flex-1"
                value={draft.unit}
                options={Object.entries(unitLabel).map(([value, label]) => ({
                  value: value as IntervalUnit,
                  label: label(),
                }))}
                onChange={(unit) => onChange({ unit })}
              />
            </div>
          </Field>
        )}
        {repeat === 'cron' && (
          <Field>
            <FieldLabel htmlFor={`${id}-cron`}>
              {m['app.servers.schedule.expression']()}
            </FieldLabel>
            <Input
              id={`${id}-cron`}
              className="font-mono"
              placeholder="0 4 * * 1"
              value={draft.cron}
              onChange={(event) => onChange({ cron: event.target.value })}
            />
          </Field>
        )}
      </div>
      {repeat === 'weekly' && (
        <ToggleGroup
          multiple
          variant="outline"
          spacing={0}
          className="w-full"
          value={draft.days}
          onValueChange={(days) => onChange({ days: days as Weekday[] })}
        >
          {WEEKDAYS.map((day) => (
            <ToggleGroupItem
              key={day}
              value={day}
              className="min-w-0 flex-1 text-muted-foreground aria-pressed:text-foreground"
            >
              {weekdayLabel(day)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
      )}
      {repeat !== 'interval' && isForeign(draft.zone) && (
        <FieldDescription>
          {m['app.servers.schedule.zone_hint']({ zone: draft.zone })}
        </FieldDescription>
      )}
    </>
  );
}

function Upcoming({
  draft,
  runs,
  error,
}: {
  draft: TaskDraft;
  runs: string[] | null | undefined;
  error: unknown;
}) {
  const noDay = draft.repeat === 'weekly' && draft.days.length === 0;
  const text = noDay
    ? m['app.servers.schedule.pick_day']()
    : error
      ? errorMessage(error)
      : runs
        ? m['app.servers.schedule.upcoming']({ times: describeRuns(runs) })
        : m['app.servers.schedule.incomplete']();

  return (
    <p
      className={cn(
        '-mt-1 text-muted-foreground',
        (noDay || !!error) && 'text-destructive',
      )}
    >
      {text}
    </p>
  );
}

function OptionFields({ draft, onChange }: FieldsProps) {
  const id = useId();
  if (draft.kind === 'backup') {
    return (
      <Field>
        <FieldLabel htmlFor={id}>{m['app.servers.schedule.keep']()}</FieldLabel>
        <CountInput
          id={id}
          value={draft.keep}
          onChange={(keep) => onChange({ keep })}
        />
        <FieldDescription>
          {m['app.servers.schedule.keep_hint']()}
        </FieldDescription>
      </Field>
    );
  }
  if (draft.kind !== 'restart' && draft.kind !== 'stop') return null;
  const warnings = [...new Set([...WARNINGS, draft.warnMinutes])].sort(
    (a, b) => a - b,
  );
  return (
    <Field>
      <FieldLabel htmlFor={id}>{m['app.servers.schedule.warn']()}</FieldLabel>
      <OptionSelect
        id={id}
        className="w-full"
        value={String(draft.warnMinutes)}
        options={warnings.map((minutes) => ({
          value: String(minutes),
          label:
            minutes === 0
              ? m['app.servers.schedule.warn_none']()
              : m['app.servers.schedule.warn_before']({
                  time: formatDuration({ minutes }),
                }),
        }))}
        onChange={(value) => onChange({ warnMinutes: Number(value) })}
      />
    </Field>
  );
}

function CountInput({
  id,
  value,
  className,
  onChange,
}: {
  id: string;
  value: number;
  className?: string;
  onChange: (value: number) => void;
}) {
  return (
    <Input
      id={id}
      type="number"
      min={1}
      className={cn('font-mono', className)}
      value={value || ''}
      onChange={(event) => onChange(Number(event.target.value))}
    />
  );
}

function RemoveTaskDialog({ server }: { server: ServerRef }) {
  const { dialog, task, close } = useTaskDialog();
  const remove = useRemoveTask(server);

  return (
    <ConfirmDialog
      open={dialog === 'remove'}
      onOpenChange={(next) => {
        if (next) return;
        close();
        remove.reset();
      }}
      title={m['app.servers.schedule.remove_title']()}
      description={m['app.servers.schedule.remove_description']()}
      confirmLabel={m['app.servers.action.delete']()}
      pending={remove.isPending}
      error={remove.error}
      onConfirm={() => {
        if (task) remove.mutate(task, { onSuccess: close });
      }}
    />
  );
}
