import { useEffect, useState } from 'react';
import type { PluginLink, PluginNotice, PluginQuestion } from '@/api';
import { plugin, system } from '@/api';
import {
  AppDialog,
  DialogBody,
  DialogFooter,
} from '@/components/layout/dialog';
import { Button } from '@/components/ui/button';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';
import { useConnection } from '@/queries/core/connection';
import { useDaemonEvent } from '@/queries/core/events';
import { usePluginNamer } from '@/queries/plugin';

const NOTICE = {
  info: notify.info,
  warn: notify.warning,
  error: notify.error,
} satisfies Record<PluginNotice['level'], typeof notify.info>;

// The shell draws plugin output and names the plugin in the title, so a plugin cannot pass itself off as Hestia.
export function PluginSurface() {
  const [questions, setQuestions] = useState<PluginQuestion[]>([]);
  const [links, setLinks] = useState<PluginLink[]>([]);

  const nameOf = usePluginNamer();
  const connection = useConnection();
  useEffect(() => {
    if (connection === 'disconnected') {
      setQuestions([]);
      setLinks([]);
    }
  }, [connection]);

  useDaemonEvent('plugin.notice', ({ plugin: id, level, message }) =>
    (NOTICE[level] ?? notify.info)(nameOf(id), { description: message }),
  );
  useDaemonEvent('plugin.question', (question) =>
    setQuestions((queue) => [...queue, question]),
  );
  useDaemonEvent('plugin.question.closed', ({ request }) =>
    setQuestions((queue) => queue.filter((q) => q.request !== request)),
  );
  useDaemonEvent('plugin.link', (link) =>
    setLinks((queue) => [...queue, link]),
  );

  const question = questions[0];
  const link = links[0];

  const settle = (accepted: boolean) => {
    if (!question) return;
    setQuestions((queue) => queue.slice(1));
    void plugin.answer(question.request, question.plugin, accepted);
  };

  const close = (open: boolean) => {
    if (!open) setLinks((queue) => queue.slice(1));
  };

  return (
    <>
      <AppDialog
        open={Boolean(question)}
        onOpenChange={(open) => !open && settle(false)}
        size="sm"
        title={m['plugin.question.title']({
          plugin: question ? nameOf(question.plugin) : '',
        })}
      >
        <DialogBody>
          <p className="text-sm whitespace-pre-wrap">{question?.message}</p>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={() => settle(false)}>
            {m['plugin.question.decline']()}
          </Button>
          <Button onClick={() => settle(true)}>
            {m['plugin.question.accept']()}
          </Button>
        </DialogFooter>
      </AppDialog>
      <AppDialog
        open={Boolean(link)}
        onOpenChange={close}
        size="sm"
        title={m['plugin.link.title']({
          plugin: link ? nameOf(link.plugin) : '',
        })}
        description={m['plugin.link.body']()}
      >
        <DialogBody>
          <p className="text-sm font-mono break-all">{link?.url}</p>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={() => close(false)}>
            {m['plugin.link.dismiss']()}
          </Button>
          <Button
            onClick={() => {
              if (link) void system.openUrl(link.url);
              close(false);
            }}
          >
            {m['plugin.link.open']()}
          </Button>
        </DialogFooter>
      </AppDialog>
    </>
  );
}
