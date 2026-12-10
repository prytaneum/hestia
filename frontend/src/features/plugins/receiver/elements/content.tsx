import { ImageIcon } from '@phosphor-icons/react';
import { useContext, useState } from 'react';
import { Empty as EmptyState } from '@/components/layout/empty';
import { Badge as BadgeChip } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { logger } from '@/lib/log';
import { pluginImage } from '@/lib/remote-image';
import { cn } from '@/lib/utils';
import { type Drawn, PluginBundle } from './types';

const log = logger('plugin-ui');

const TONE = {
  neutral: 'text-foreground',
  success: 'text-primary',
  warning: 'text-amber',
  danger: 'text-destructive',
} as const;

const BADGE = {
  neutral: 'secondary',
  success: 'default',
  warning: 'outline',
  danger: 'destructive',
} as const;

const cell = (value: unknown) =>
  typeof value === 'string' ||
  typeof value === 'number' ||
  typeof value === 'boolean'
    ? String(value)
    : '';

export function Text({
  variant = 'body',
  tone = 'neutral',
  children,
  anchor,
}: Drawn<'Text'>) {
  const className = cn(TONE[tone]);
  if (variant === 'heading') {
    return (
      <h3
        {...anchor}
        className={cn('font-heading text-sm font-medium', className)}
      >
        {children}
      </h3>
    );
  }
  if (variant === 'code') {
    return (
      <code {...anchor} className={cn('font-mono text-xs', className)}>
        {children}
      </code>
    );
  }
  return (
    <p
      {...anchor}
      className={cn(
        'text-xs/relaxed',
        variant === 'caption' && 'text-muted-foreground',
        className,
      )}
    >
      {children}
    </p>
  );
}

export function Badge({ tone = 'neutral', children, anchor }: Drawn<'Badge'>) {
  return (
    <BadgeChip {...anchor} variant={BADGE[tone]}>
      {children}
    </BadgeChip>
  );
}

export function Image({ src, alt, width, height, anchor }: Drawn<'Image'>) {
  const { plugin, digest } = useContext(PluginBundle);
  const url = pluginImage(plugin, digest, src);
  const [failed, setFailed] = useState<string>();
  if (url && failed !== url) {
    return (
      <img
        {...anchor}
        src={url}
        alt={alt}
        style={{ width, height }}
        className="max-w-full object-contain"
        onError={() => setFailed(url)}
      />
    );
  }
  const frame = {
    ...anchor,
    style: { width, height },
    className:
      'flex min-h-8 min-w-8 items-center justify-center bg-muted text-muted-foreground',
  };
  const glyph = <ImageIcon className="size-4" aria-hidden />;
  return alt ? (
    <div {...frame} role="img" aria-label={alt}>
      {glyph}
    </div>
  ) : (
    <div {...frame} aria-hidden>
      {glyph}
    </div>
  );
}

export function Empty({
  title,
  description,
  children,
  anchor,
}: Drawn<'Empty'>) {
  return (
    <div {...anchor} role="status">
      <EmptyState description={description} action={children}>
        {title}
      </EmptyState>
    </div>
  );
}

export function Table({
  label,
  rows,
  rowKey,
  columns,
  rowActions,
  onRowAction,
  anchor,
}: Drawn<'Table'>) {
  return (
    <table {...anchor} className="w-full text-left text-xs">
      <caption className="sr-only">{label}</caption>
      <thead>
        <tr className="border-b border-border text-muted-foreground">
          {columns.map((column) => (
            <th
              key={column.key}
              scope="col"
              className="px-2 py-1.5 font-medium"
            >
              {column.label ?? column.key}
            </th>
          ))}
          {rowActions?.length ? (
            <th scope="col" className="px-2 py-1.5">
              <span className="sr-only">{label}</span>
            </th>
          ) : null}
        </tr>
      </thead>
      <tbody>
        {rows.map((row, index) => {
          const key = cell((row as Record<string, unknown>)[rowKey]);
          return (
            <tr key={key || index} className="border-b border-border">
              {columns.map((column) => (
                <td key={column.key} className="px-2 py-1.5">
                  {cell((row as Record<string, unknown>)[column.key])}
                </td>
              ))}
              {rowActions?.length ? (
                <td className="px-2 py-1">
                  <div className="flex gap-1">
                    {rowActions.map((action) => (
                      <Button
                        key={action.id}
                        size="xs"
                        variant="outline"
                        aria-label={`${action.label}: ${key}`}
                        onClick={() =>
                          onRowAction?.({ action: action.id, key })
                        }
                      >
                        {action.label}
                      </Button>
                    ))}
                  </div>
                </td>
              ) : null}
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}

export function List({ label, items, onSelect, anchor }: Drawn<'List'>) {
  return (
    <ul {...anchor} aria-label={label} className="divide-y divide-border">
      {items.map((item) => {
        const body = (
          <>
            <span className="block text-xs font-medium">{item.title}</span>
            {item.description && (
              <span className="block text-[11px] text-muted-foreground">
                {item.description}
              </span>
            )}
          </>
        );
        return (
          <li key={item.id}>
            {onSelect ? (
              <button
                type="button"
                className="block min-h-6 w-full px-2 py-1.5 text-left hover:bg-muted focus-visible:ring-1 focus-visible:ring-ring/50 focus-visible:outline-none"
                onClick={() => onSelect({ id: item.id })}
              >
                {body}
              </button>
            ) : (
              <div className="px-2 py-1.5">{body}</div>
            )}
          </li>
        );
      })}
    </ul>
  );
}

export function Copy({ label, value, onCopied, anchor }: Drawn<'Copy'>) {
  return (
    <Button
      {...anchor}
      size="sm"
      variant="outline"
      onClick={() =>
        navigator.clipboard.writeText(value).then(
          () => onCopied?.({}),
          () => log.warn('the clipboard refused a plugin copy'),
        )
      }
    >
      {label}
    </Button>
  );
}
