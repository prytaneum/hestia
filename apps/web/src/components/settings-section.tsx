import type { ReactNode } from 'react';

import { FieldDescription, FieldLegend, FieldSet } from '@/components/ui/field';

export function SettingsSection({
  title,
  description,
  actions,
  children,
}: {
  title: ReactNode;
  description?: ReactNode;
  actions?: ReactNode;
  children?: ReactNode;
}) {
  const hint = description && (
    <FieldDescription>{description}</FieldDescription>
  );

  return (
    <FieldSet>
      <FieldLegend>{title}</FieldLegend>
      {actions ? (
        <div className="flex items-start justify-between gap-4">
          {hint}
          <div className="flex shrink-0 gap-2">{actions}</div>
        </div>
      ) : (
        hint
      )}
      {children}
    </FieldSet>
  );
}
