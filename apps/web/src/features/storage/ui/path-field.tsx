import { CheckIcon, CopyIcon } from '@phosphor-icons/react';

import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput,
} from '@/components/ui/input-group';
import { useCopy } from '@/hooks/use-copy';
import { m } from '@/paraglide/messages.js';

export function PathField({ id, path }: { id?: string; path: string }) {
  const { copied, copy } = useCopy();
  const label = copied ? m['app.status.copied']() : m['app.action.copy_path']();

  return (
    <InputGroup>
      <InputGroupInput id={id} readOnly value={path} className="font-mono" />
      <InputGroupAddon align="inline-end">
        <InputGroupButton
          size="icon-xs"
          aria-label={label}
          title={label}
          onClick={() => copy(path)}
        >
          {copied ? <CheckIcon /> : <CopyIcon />}
        </InputGroupButton>
      </InputGroupAddon>
    </InputGroup>
  );
}
