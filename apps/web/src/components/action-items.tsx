import type { Icon } from '@phosphor-icons/react';
import {
  type ComponentType,
  Fragment,
  type ReactElement,
  type ReactNode,
} from 'react';

interface ActionBase {
  id: string;
  label: string;
  icon: Icon;
  disabled?: boolean;
  destructive?: boolean;
  shortcut?: string;
}

export type Action = ActionBase &
  (
    | { onSelect: () => void; href?: undefined }
    | { href: string; onSelect?: undefined }
  );

interface MenuItemProps {
  variant?: 'default' | 'destructive';
  disabled?: boolean;
  onClick?: () => void;
  render?: ReactElement;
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
      href,
      disabled,
      destructive,
      shortcut,
    }) => {
      const content = (
        <>
          <ActionIcon />
          {label}
          {shortcut && (
            <kbd className="ml-auto pl-4 font-sans text-muted-foreground">
              {shortcut}
            </kbd>
          )}
        </>
      );
      return (
        <Fragment key={id}>
          {destructive && <Separator />}
          <MenuItem
            variant={destructive ? 'destructive' : 'default'}
            disabled={disabled}
            onClick={onSelect}
            render={
              href ? (
                <a href={href} target="_blank" rel="noopener noreferrer">
                  {content}
                </a>
              ) : undefined
            }
          >
            {content}
          </MenuItem>
        </Fragment>
      );
    },
  );
}
