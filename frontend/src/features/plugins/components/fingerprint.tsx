import { CheckIcon, CopyIcon } from '@phosphor-icons/react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { useSaveState } from '@/hooks/use-save-state';
import { m } from '@/paraglide/messages.js';
import { shortFingerprint } from '../lib';

export function Fingerprint({ value }: { value: string }) {
  const [full, setFull] = useState(false);
  const copy = useSaveState();
  const copied = copy.state === 'saved';

  if (!value) {
    return <span className="text-xs">{m['plugin.manager.detail.none']()}</span>;
  }

  return (
    <span className="inline-flex min-w-0 items-center gap-1">
      <button
        type="button"
        aria-pressed={full}
        title={m['plugin.manager.fingerprint.toggle']()}
        onClick={() => setFull((shown) => !shown)}
        className={`min-w-0 text-left font-mono text-xs hover:underline ${full ? 'break-all' : 'truncate'}`}
      >
        {full ? value : shortFingerprint(value)}
      </button>
      <Button
        variant="ghost"
        size="icon-sm"
        className="shrink-0"
        aria-label={m['plugin.manager.fingerprint.copy']()}
        onClick={() =>
          void copy.run(() => navigator.clipboard.writeText(value))
        }
      >
        {copied ? <CheckIcon aria-hidden /> : <CopyIcon aria-hidden />}
      </Button>
      <span role="status" className="sr-only">
        {copied ? m['app.status.copied']() : ''}
      </span>
    </span>
  );
}
