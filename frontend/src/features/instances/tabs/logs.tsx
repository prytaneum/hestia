import { FileTextIcon } from '@phosphor-icons/react';

import type { ProcessInfo } from '@/api';
import { LogView } from '@/components/display/log-view';
import { Empty } from '@/components/layout/empty';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { TabToolbar } from '@/features/shared/entry/detail';
import { sessionStart } from '@/lib/sessions';
import { m } from '@/paraglide/messages.js';
import { useInstanceLogs } from '@/queries/instance';

const ALL = 'all';

export function InstanceLogsTab({
  id,
  name,
  sessions,
  session,
  onSessionChange,
}: {
  id: string;
  name: string;
  sessions: ProcessInfo[];
  session: string | null;
  onSessionChange: (session: string | null) => void;
}) {
  const selected =
    session && sessions.some((entry) => entry.id === session) ? session : null;
  const logs = useInstanceLogs(id, {
    follow: true,
    tail: 500,
    session: selected ?? undefined,
  });

  const options = [
    { value: ALL, label: m['instance.logs.all_sessions']() },
    ...sessions.map((entry) => ({
      value: entry.id,
      label: m['entry.session.name']({ time: sessionStart(entry) }),
    })),
  ];

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {sessions.length > 1 && (
        <TabToolbar className="justify-end">
          <Select
            items={options}
            value={selected ?? ALL}
            onValueChange={(value) =>
              onSessionChange(value === ALL ? null : String(value))
            }
          >
            <SelectTrigger className="w-44" size="sm">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {options.map((option) => (
                <SelectItem key={option.value} value={option.value}>
                  {option.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </TabToolbar>
      )}

      {logs.lines.length === 0 ? (
        <Empty className="h-full" icon={FileTextIcon}>
          {m['instance.logs_empty']()}
        </Empty>
      ) : (
        <LogView
          aria-label={name}
          rows={logs.lines.map((entry) => ({ text: entry.line }))}
        />
      )}
    </div>
  );
}
