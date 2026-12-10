import { XIcon } from '@phosphor-icons/react';

import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';
import { cancelJob, type Job } from '@/queries/jobs';

export function CancelJobButton({ job, title }: { job: Job; title: string }) {
  return (
    <Button
      variant="ghost"
      size="icon-xs"
      aria-label={m['app.jobs.cancel']({ title })}
      onClick={() => {
        cancelJob(job.id).catch(() => {});
      }}
    >
      <XIcon />
    </Button>
  );
}
