import {
  CaretRightIcon,
  FileIcon,
  FolderSimpleIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';
import { useState } from 'react';

import { Checkbox } from '@/components/ui/checkbox';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  checkState,
  type ExportNode,
  type Picked,
  toggleNode,
} from '../model/export';

const INDENT_REM = 1.25;

export function ExportTreeView({
  nodes,
  selected,
  picked,
  onChange,
}: {
  nodes: readonly ExportNode[];
  selected: ReadonlySet<string>;
  picked: ReadonlyMap<string, Picked>;
  onChange: (selected: Set<string>) => void;
}) {
  const [expanded, setExpanded] = useState<ReadonlySet<string>>(new Set());

  const toggleExpanded = (path: string) =>
    setExpanded((current) => {
      const next = new Set(current);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });

  const render = (node: ExportNode, depth: number) => {
    const state = checkState(node, selected, picked);
    const folder = node.children !== null;
    const open = folder && expanded.has(node.path);
    return (
      <li key={node.path}>
        <div
          className="flex h-8 items-center gap-2 pr-4 hover:bg-muted/50"
          style={{ paddingLeft: `${0.75 + depth * INDENT_REM}rem` }}
        >
          {folder ? (
            <button
              type="button"
              aria-expanded={open}
              className="grid size-4 shrink-0 place-items-center text-muted-foreground hover:text-foreground"
              aria-label={
                open
                  ? m['app.instances.export.collapse']({ name: node.name })
                  : m['app.instances.export.expand']({ name: node.name })
              }
              onClick={() => toggleExpanded(node.path)}
            >
              <CaretRightIcon
                className={cn(
                  'size-3 transition-transform',
                  open && 'rotate-90',
                )}
              />
            </button>
          ) : (
            <span className="size-4 shrink-0" />
          )}
          <Checkbox
            checked={state === 'checked'}
            indeterminate={state === 'mixed'}
            aria-label={m['app.instances.export.include']({ name: node.name })}
            onCheckedChange={() =>
              onChange(toggleNode(node, state !== 'checked', selected))
            }
          />
          {folder ? (
            <FolderSimpleIcon className="size-4 shrink-0 text-muted-foreground" />
          ) : (
            <FileIcon className="size-4 shrink-0 text-muted-foreground" />
          )}
          <span
            className={cn(
              'min-w-0 flex-1 truncate text-sm',
              state === 'unchecked' && 'text-muted-foreground',
            )}
          >
            {node.name}
          </span>
          <span className="shrink-0 text-xs text-muted-foreground tabular-nums">
            {formatBytes(node.size)}
          </span>
        </div>
        {open && node.children && (
          <ul>{node.children.map((child) => render(child, depth + 1))}</ul>
        )}
      </li>
    );
  };

  return (
    <ul className="min-h-0 flex-1 overflow-y-auto py-1">
      {nodes.map((node) => render(node, 0))}
    </ul>
  );
}
