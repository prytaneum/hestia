import { CheckIcon, CopyIcon } from '@phosphor-icons/react';
import { useEffect, useState } from 'react';

import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput,
} from '@/components/ui/input-group';
import { m } from '@/paraglide/messages.js';

const COPIED_MS = 1500;

export function PathField({ id, path }: { id?: string; path: string }) {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), COPIED_MS);
    return () => clearTimeout(timer);
  }, [copied]);

  const label = copied
    ? m['app.settings.storage.copied']()
    : m['app.settings.storage.copy']();

  return (
    <InputGroup>
      <InputGroupInput id={id} readOnly value={path} className="font-mono" />
      <InputGroupAddon align="inline-end">
        <InputGroupButton
          size="icon-xs"
          aria-label={label}
          title={label}
          onClick={() =>
            navigator.clipboard.writeText(path).then(() => setCopied(true))
          }
        >
          {copied ? <CheckIcon /> : <CopyIcon />}
        </InputGroupButton>
      </InputGroupAddon>
    </InputGroup>
  );
}
