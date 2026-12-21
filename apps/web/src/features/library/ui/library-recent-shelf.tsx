import { CaretLeftIcon, CaretRightIcon } from '@phosphor-icons/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

const PAGE = 0.8;

interface Edges {
  start: boolean;
  end: boolean;
}

export function RecentShelf({
  title,
  children,
}: {
  title: string;
  children: ReactNode;
}) {
  const scroller = useRef<HTMLDivElement>(null);
  const track = useRef<HTMLDivElement>(null);
  const [edges, setEdges] = useState<Edges>({ start: true, end: true });

  useEffect(() => {
    const element = scroller.current;
    const content = track.current;
    if (!element || !content) return;
    const update = () =>
      setEdges({
        start: element.scrollLeft <= 1,
        end:
          element.scrollLeft + element.clientWidth >= element.scrollWidth - 1,
      });
    update();
    const observer = new ResizeObserver(update);
    observer.observe(element);
    observer.observe(content);
    element.addEventListener('scroll', update, { passive: true });
    return () => {
      observer.disconnect();
      element.removeEventListener('scroll', update);
    };
  }, []);

  const page = (direction: 1 | -1) => {
    const element = scroller.current;
    if (!element) return;
    element.scrollBy({
      left: direction * element.clientWidth * PAGE,
      behavior: 'smooth',
    });
  };

  return (
    <section className="flex min-w-0 shrink-0 flex-col gap-2.5 py-4">
      <div className="flex items-center justify-between px-4">
        <h2 className="text-sm font-semibold">{title}</h2>
        {!(edges.start && edges.end) && (
          <div className="flex gap-1">
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={m['app.action.back']()}
              disabled={edges.start}
              onClick={() => page(-1)}
            >
              <CaretLeftIcon />
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={m['app.action.next']()}
              disabled={edges.end}
              onClick={() => page(1)}
            >
              <CaretRightIcon />
            </Button>
          </div>
        )}
      </div>
      <div
        ref={scroller}
        className="snap-x snap-mandatory scroll-px-4 overflow-x-auto px-4 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
      >
        <div
          ref={track}
          className="flex w-max gap-3 py-px *:w-40 *:shrink-0 *:snap-start"
        >
          {children}
        </div>
      </div>
    </section>
  );
}
