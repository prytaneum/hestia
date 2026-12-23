import type { Icon } from '@phosphor-icons/react';
import { type ComponentType, Fragment, type ReactNode } from 'react';

export interface Action {
  id: string;
  label: string;
  icon: Icon;
  onSelect: () => void;
  disabled?: boolean;
  destructive?: boolean;
  shortcut?: string;
}

interface MenuItemProps {
  variant?: 'default' | 'destructive';
  disabled?: boolean;
  onClick?: () => void;
  children?: ReactNode;
}

export function ActionItems({
  actions,
  item: MenuItem,
  separator: Separator,
}: {
  actions: Action[];
  item: ComponentType<MenuItemProps>;
  separator: ComponentType;
}) {
  return actions.map(
    ({
      id,
      label,
      icon: ActionIcon,
      onSelect,
      disabled,
      destructive,
      shortcut,
    }) => (
      <Fragment key={id}>
        {destructive && <Separator />}
        <MenuItem
          variant={destructive ? 'destructive' : 'default'}
          disabled={disabled}
          onClick={onSelect}
        >
          <ActionIcon />
          {label}
          {shortcut && (
            <kbd className="ml-auto pl-4 font-sans text-muted-foreground">
              {shortcut}
            </kbd>
          )}
        </MenuItem>
      </Fragment>
    ),
  );
}
