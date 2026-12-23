import { useEffect } from 'react';

const OVERLAYS = '[role=dialog], [role=alertdialog], [role=menu]';

function pressed(event: KeyboardEvent): string {
  const key = event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [
    (event.ctrlKey || event.metaKey) && 'Ctrl',
    event.altKey && 'Alt',
    event.shiftKey && 'Shift',
    key,
  ]
    .filter(Boolean)
    .join('+');
}

export function useShortcut(
  shortcut: string,
  onPress: (event: KeyboardEvent) => void,
) {
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (event.defaultPrevented || pressed(event) !== shortcut) return;
      if ((event.target as Element).closest?.(OVERLAYS)) return;
      onPress(event);
    };
    window.addEventListener('keydown', press);
    return () => window.removeEventListener('keydown', press);
  }, [shortcut, onPress]);
}
