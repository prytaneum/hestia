import { BugBeetleIcon } from '@phosphor-icons/react';
import { useMutation } from '@tanstack/react-query';
import { system } from '@/api';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';
import { PluginFault } from './fault';

export function OpenInspector() {
  const open = useMutation({
    mutationFn: system.openInspector,
    meta: { notify: false },
  });
  return (
    <>
      <PluginFault error={open.error} />
      <Button
        variant="outline"
        size="sm"
        disabled={open.isPending}
        onClick={() => open.mutate()}
      >
        <BugBeetleIcon aria-hidden />
        {m['plugin.manager.inspector.action']()}
      </Button>
    </>
  );
}
