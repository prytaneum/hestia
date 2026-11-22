import { errorHint, errorMessage } from '@/api';

export function PluginFault({ error, id }: { error: unknown; id?: string }) {
  if (!error) return null;
  const hint = errorHint(error);
  return (
    <p id={id} role="alert" className="text-xs text-destructive">
      {errorMessage(error)}
      {hint && <span className="text-muted-foreground"> {hint}</span>}
    </p>
  );
}
