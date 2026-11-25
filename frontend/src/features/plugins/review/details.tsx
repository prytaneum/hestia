import type { GrantedSchedule } from '@/api';
import { m } from '@/paraglide/messages.js';

export function ReviewSchedules({
  schedules,
}: {
  schedules: GrantedSchedule[];
}) {
  return (
    <ul className="space-y-1 text-xs">
      {schedules.map((schedule) => (
        <li key={schedule.id}>
          <code className="break-all">{schedule.id}</code>{' '}
          {m['plugin.manager.review.every']({ every: schedule.every })}
        </li>
      ))}
    </ul>
  );
}

export function ReviewNeeds({ needs }: { needs: string[] }) {
  return (
    <p className="flex flex-wrap gap-1.5 text-xs">
      {needs.map((need) => (
        <code key={need} className="break-all bg-muted px-1.5 py-0.5">
          {need}
        </code>
      ))}
    </p>
  );
}
