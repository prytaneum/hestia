import { MagnifyingGlassIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import type { Ref } from 'react';

import { Input } from '@/components/ui/input';

export function SearchInput({
  ref,
  value,
  onChange,
  placeholder,
  className,
}: {
  ref?: Ref<HTMLInputElement>;
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  className?: string;
}) {
  return (
    <div className={cn('relative', className)}>
      <MagnifyingGlassIcon className="-translate-y-1/2 absolute top-1/2 left-2.5 size-3.5 text-muted-foreground" />
      <Input
        ref={ref}
        type="search"
        className="pl-8"
        placeholder={placeholder}
        aria-label={placeholder}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </div>
  );
}
