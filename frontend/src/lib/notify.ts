import { toast } from 'sonner';
import {
  errorHint,
  errorMessage,
  JobCancelled,
  JobInterrupted,
  type WarningInfo,
  warningHint,
  warningMessage,
} from '@/api';
import { record } from '@/lib/notifications';
import { m } from '@/paraglide/messages.js';

const SUCCESS_MS = 6_000;
const WARNING_MS = 8_000;

export type NotifyAction = { label: string; onClick: () => void };

export type NotifyOptions = {
  id?: string;
  description?: string;
  action?: NotifyAction;
  quiet?: boolean;
};

export type Outcome = {
  id: string;
  title: string;
  description?: string;
  action?: NotifyAction;
  warnings?: WarningInfo[];
  failures?: { failed: number; total?: number };
};

type Kind = 'success' | 'info' | 'warning' | 'error';

const DURATIONS: Record<Kind, number> = {
  success: SUCCESS_MS,
  info: SUCCESS_MS,
  warning: WARNING_MS,
  error: Number.POSITIVE_INFINITY,
};

let unnamed = 0;

function show(kind: Kind, title: string, options: NotifyOptions = {}) {
  const { action, quiet, description } = options;
  unnamed += 1;
  const id = options.id ?? `notice-${unnamed}`;
  record({ id, kind, title, description, action });
  if (quiet) return;
  const duration = action ? Number.POSITIVE_INFINITY : DURATIONS[kind];
  toast[kind](title, {
    id,
    description,
    closeButton: duration === Number.POSITIVE_INFINITY,
    duration,
    action: action && { label: action.label, onClick: action.onClick },
  });
}

function outcomeDescription({
  description,
  warnings = [],
  failures,
}: Pick<Outcome, 'description' | 'warnings' | 'failures'>) {
  const parts: string[] = description ? [description] : [];
  if (failures && failures.failed > 0) {
    parts.push(
      failures.total === undefined
        ? m['app.toast.failed_only']({ failed: failures.failed })
        : m['app.toast.failed_count']({
            failed: failures.failed,
            total: failures.total,
          }),
    );
  }
  if (warnings.length === 1) parts.push(warningMessage(warnings[0]));
  else if (warnings.length > 1) {
    parts.push(m['app.toast.warning_count']({ count: warnings.length }));
  }
  return parts.join(' · ') || undefined;
}

export const notify = {
  success: (title: string, options?: NotifyOptions) =>
    show('success', title, options),
  info: (title: string, options?: NotifyOptions) =>
    show('info', title, options),
  warning: (title: string, options?: NotifyOptions) =>
    show('warning', title, options),
  error: (title: string, options?: NotifyOptions) =>
    show('error', title, options),

  outcome(outcome: Outcome, { quiet }: { quiet?: boolean } = {}) {
    const degraded =
      (outcome.warnings?.length ?? 0) > 0 ||
      (outcome.failures?.failed ?? 0) > 0;
    return show(degraded ? 'warning' : 'success', outcome.title, {
      id: outcome.id,
      description: outcomeDescription(outcome),
      action: outcome.action,
      quiet,
    });
  },

  warnings(warnings: WarningInfo[] | undefined, { id }: { id: string }) {
    const [first, ...rest] = warnings ?? [];
    if (!first) return;
    const parts = [warningHint(first)];
    if (rest.length > 0) {
      parts.push(m['app.toast.warning_count']({ count: rest.length + 1 }));
    }
    return show('warning', warningMessage(first), {
      id,
      description: parts.filter(Boolean).join(' · ') || undefined,
    });
  },

  failure(
    error: unknown,
    {
      id,
      title,
      action,
      quiet,
    }: { id: string; title?: string; action?: NotifyAction; quiet?: boolean },
  ) {
    if (error instanceof JobCancelled || error instanceof JobInterrupted) {
      return;
    }
    const description = [title ? errorMessage(error) : '', errorHint(error)]
      .filter(Boolean)
      .join(' ');
    return show('error', title ?? errorMessage(error), {
      id,
      description: description || undefined,
      action,
      quiet,
    });
  },

  fail(error: unknown, options?: NotifyOptions) {
    return show('error', errorMessage(error), {
      ...options,
      description: errorHint(error) || options?.description,
    });
  },

  dismissAll() {
    toast.dismiss();
  },

  async promise<T>(
    promise: Promise<T>,
    options: {
      id: string;
      loading: string;
      success: (value: T) => string;
      error?: string;
    },
  ): Promise<T> {
    const { id, loading } = options;
    toast.loading(loading, { id, closeButton: true });
    try {
      const value = await promise;
      show('success', options.success(value), { id });
      return value;
    } catch (error) {
      toast.dismiss(id);
      notify.failure(error, { id, title: options.error });
      throw error;
    }
  },
};
