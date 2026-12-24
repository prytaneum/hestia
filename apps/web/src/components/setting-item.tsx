import type { ReactNode } from 'react';

import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemTitle,
} from '@/components/ui/item';

export function SettingList({ children }: { children: ReactNode }) {
  return <ItemGroup className="gap-2">{children}</ItemGroup>;
}

export function SettingItem({
  htmlFor,
  label,
  description,
  children,
}: {
  htmlFor?: string;
  label: ReactNode;
  description?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <Item variant="outline" role="listitem">
      <ItemContent>
        <ItemTitle>
          {htmlFor ? <label htmlFor={htmlFor}>{label}</label> : label}
        </ItemTitle>
        {description && <ItemDescription>{description}</ItemDescription>}
      </ItemContent>
      {children && <ItemActions>{children}</ItemActions>}
    </Item>
  );
}
