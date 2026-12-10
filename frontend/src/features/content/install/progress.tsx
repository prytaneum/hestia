import { DialogBody } from '@/components/layout/dialog';
import {
  Progress,
  ProgressLabel,
  ProgressValue,
} from '@/components/ui/progress';
import { m } from '@/paraglide/messages.js';

export function InstallProgress({
  progress,
}: {
  progress: {
    current: number;
    total: number;
    detail?: string | null;
    phase?: string | null;
  } | null;
}) {
  const percent =
    progress && progress.total > 0
      ? Math.round((progress.current / progress.total) * 100)
      : 0;
  const phase = progress?.detail || progress?.phase || '';

  return (
    <DialogBody className="flex flex-col justify-center">
      <Progress value={percent}>
        <ProgressLabel>{phase || m['content.installing']()}</ProgressLabel>
        <ProgressValue />
      </Progress>
    </DialogBody>
  );
}
