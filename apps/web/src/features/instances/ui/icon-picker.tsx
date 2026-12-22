import { PencilSimpleIcon, ShuffleIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { type ComponentProps, type ReactNode, useState } from 'react';

import type { IconChoice, InstanceIcon } from '@/api/instance';
import type { TileSubject } from '@/components/tile-preview';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { randomIcon } from '../model/icon';
import { IconEditor } from './icon-editor';

export function IconPicker({
  icon,
  image,
  subject,
  disabled = false,
  onChange,
  children,
}: {
  icon: InstanceIcon | IconChoice | null;
  image: string | null | undefined;
  subject: TileSubject;
  disabled?: boolean;
  onChange: (icon: IconChoice | null) => void;
  children: ReactNode;
}) {
  const [editing, setEditing] = useState(false);
  const generated = icon?.kind === 'generated' ? icon : undefined;
  const edit = m['app.instances.icon.edit']();
  const shuffle = m['app.instances.icon.shuffle']();

  return (
    <div className="flex items-center gap-2">
      <IconEditTrigger
        className="mr-1"
        disabled={disabled}
        onClick={() => setEditing(true)}
      >
        {children}
      </IconEditTrigger>
      <Button
        type="button"
        variant="outline"
        size="sm"
        disabled={disabled}
        onClick={() => setEditing(true)}
      >
        {edit}
      </Button>
      <Button
        type="button"
        variant="outline"
        size="icon-sm"
        disabled={disabled}
        aria-label={shuffle}
        title={shuffle}
        onClick={() => onChange(randomIcon(generated))}
      >
        <ShuffleIcon />
      </Button>
      <IconEditor
        open={editing}
        onOpenChange={setEditing}
        icon={icon}
        image={image}
        subject={subject}
        onSave={onChange}
      />
    </div>
  );
}

export function IconEditTrigger({
  className,
  children,
  ...props
}: ComponentProps<'button'>) {
  const label = m['app.instances.icon.edit']();

  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      className={cn(
        'group/icon relative outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none',
        className,
      )}
      {...props}
    >
      {children}
      <span className="absolute inset-0 grid place-items-center bg-background/70 opacity-0 transition-opacity group-hover/icon:opacity-100 group-focus-visible/icon:opacity-100">
        <PencilSimpleIcon className="size-1/4 max-h-7 min-h-4" />
      </span>
    </button>
  );
}
