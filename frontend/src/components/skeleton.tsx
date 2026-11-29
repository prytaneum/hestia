import { cn, slots } from '@/lib/utils';

export function Bone({ className }: { className?: string }) {
  return (
    <div aria-hidden className={cn('animate-pulse bg-muted', className)} />
  );
}

export function CardGridSkeleton({
  grid,
  count,
  card,
  header = false,
}: {
  grid: string;
  count: number;
  card: string;
  header?: boolean;
}) {
  return (
    <div>
      {header && <Bone className="mb-3 h-3 w-24" />}
      <div className={grid}>
        {slots(count).map((slot) => (
          <Bone key={slot} className={card} />
        ))}
      </div>
    </div>
  );
}
