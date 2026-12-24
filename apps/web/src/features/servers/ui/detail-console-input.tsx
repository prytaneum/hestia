import { CaretRightIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { type KeyboardEvent, useId, useMemo, useRef, useState } from 'react';

import type { Server } from '@/api/server';
import { ErrorText } from '@/components/error-text';
import { Input } from '@/components/ui/input';
import { m } from '@/paraglide/messages.js';

import { commandHistory } from '../model/console';
import { useConsole } from '../queries/console';

interface Asked {
  id: number;
  before: string;
  after: string;
}

export function ConsoleInput({
  server,
  onSent,
}: {
  server: Server;
  onSent?: () => void;
}) {
  const { live, stream, lines, completion, error, send } = useConsole(server);
  const listId = useId();
  const input = useRef<HTMLInputElement>(null);
  const requests = useRef(completion?.id ?? 0);
  const history = useMemo(() => commandHistory(lines), [lines]);
  const [text, setText] = useState('');
  const [recalled, setRecalled] = useState<number | null>(null);
  const [asked, setAsked] = useState<Asked | null>(null);
  const [active, setActive] = useState(0);

  const running = server.status.state === 'running';
  const ready = running && live && stream !== null;
  const options =
    asked && ready && completion?.id === asked.id ? completion.values : [];
  const open = options.length > 0;
  const hint = !running
    ? m['app.servers.console.stopped']()
    : ready
      ? m['app.servers.console.placeholder']()
      : m['app.servers.console.connecting']();

  const edit = (next: string) => {
    setText(next);
    setAsked(null);
  };

  const recall = (step: number) => {
    const index = (recalled ?? history.length) + step;
    if (index < 0 || index > history.length) return;
    const latest = index === history.length;
    setRecalled(latest ? null : index);
    edit(latest ? '' : history[index]);
  };

  const complete = () => {
    const caret = input.current?.selectionStart ?? text.length;
    const before = text.slice(0, caret);
    requests.current += 1;
    setActive(0);
    setAsked({ id: requests.current, before, after: text.slice(caret) });
    send({ type: 'complete', id: requests.current, text: before });
  };

  const accept = (value: string) => {
    if (!asked || !completion) return;
    const before = asked.before.slice(0, completion.start) + value;
    edit(before + asked.after);
    requestAnimationFrame(() =>
      input.current?.setSelectionRange(before.length, before.length),
    );
  };

  const submit = () => {
    const command = text.trim();
    if (!command) return;
    send({ type: 'command', command });
    onSent?.();
    setRecalled(null);
    edit('');
  };

  const choose = (event: KeyboardEvent) => {
    switch (event.key) {
      case 'ArrowUp':
        setActive((active + options.length - 1) % options.length);
        return true;
      case 'ArrowDown':
        setActive((active + 1) % options.length);
        return true;
      case 'Tab':
      case 'Enter':
        accept(options[active]);
        return true;
      case 'Escape':
        setAsked(null);
        return true;
      default:
        return false;
    }
  };

  const type = (event: KeyboardEvent) => {
    switch (event.key) {
      case 'ArrowUp':
        recall(-1);
        return true;
      case 'ArrowDown':
        recall(1);
        return true;
      case 'Tab':
        if (!text.trim()) return false;
        complete();
        return true;
      case 'Enter':
        submit();
        return true;
      default:
        return false;
    }
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.nativeEvent.isComposing || event.shiftKey) return;
    const handled = open ? choose(event) : type(event);
    if (handled) event.preventDefault();
  };

  return (
    <div className="relative shrink-0 border-t border-border">
      {open && (
        <div
          id={listId}
          role="listbox"
          aria-label={m['app.servers.console.suggestions']()}
          className="absolute bottom-full left-7 z-10 mb-1 max-h-48 min-w-48 overflow-y-auto border border-border bg-popover p-1 font-mono text-xs text-popover-foreground shadow-md"
        >
          {options.map((value, index) => (
            <div
              key={value}
              ref={
                index === active
                  ? (node) => node?.scrollIntoView({ block: 'nearest' })
                  : undefined
              }
              id={`${listId}-${index}`}
              role="option"
              tabIndex={-1}
              aria-selected={index === active}
              className={cn(
                'cursor-default px-2 py-1',
                index === active && 'bg-accent text-accent-foreground',
              )}
              onMouseEnter={() => setActive(index)}
              onMouseDown={(event) => {
                event.preventDefault();
                accept(value);
              }}
            >
              {value}
            </div>
          ))}
        </div>
      )}
      {running && error && (
        <ErrorText error={error} className="px-3 pt-2 text-xs" />
      )}
      <div className="flex items-center gap-1 pl-3">
        <CaretRightIcon
          weight="bold"
          className={cn('size-3 text-ember', !ready && 'text-muted-foreground')}
        />
        <Input
          ref={input}
          role="combobox"
          aria-label={m['app.servers.console.placeholder']()}
          aria-autocomplete="list"
          aria-expanded={open}
          aria-controls={open ? listId : undefined}
          aria-activedescendant={open ? `${listId}-${active}` : undefined}
          autoComplete="off"
          spellCheck={false}
          className="h-9 border-0 bg-transparent font-mono focus-visible:ring-0 disabled:bg-transparent dark:bg-transparent dark:disabled:bg-transparent"
          placeholder={hint}
          disabled={!ready}
          value={text}
          onChange={(event) => {
            setRecalled(null);
            edit(event.target.value);
          }}
          onBlur={() => setAsked(null)}
          onKeyDown={onKeyDown}
        />
        {ready && (
          <span className="shrink-0 pr-3 text-[11px] text-muted-foreground">
            {m['app.servers.console.tab_hint']()}
          </span>
        )}
      </div>
    </div>
  );
}
