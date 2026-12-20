import { CaretLeftIcon, CaretRightIcon } from '@phosphor-icons/react';
import { type KeyboardEvent, useEffect, useRef } from 'react';

import { type Screenshot, screenshotsApi } from '@/api/screenshots';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { formatBytes, formatDate, formatTime } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { screenshotKey } from '../model/rows';
import { useScreenshotActions } from './screenshot-actions';
import { ScreenshotImage } from './screenshot-image';

export function GalleryViewer({
  screenshots,
  viewing,
  instanceName,
  onView,
  onClose,
}: {
  screenshots: Screenshot[];
  viewing: string | null;
  instanceName: (id: string) => string;
  onView: (screenshot: Screenshot) => void;
  onClose: () => void;
}) {
  const index = screenshots.findIndex(
    (screenshot) => screenshotKey(screenshot) === viewing,
  );
  const lastIndex = useRef(0);
  const open = viewing !== null;
  const current = screenshots[index];

  useEffect(() => {
    if (index >= 0) {
      lastIndex.current = index;
      return;
    }
    if (!open) return;
    const neighbour =
      screenshots[Math.min(lastIndex.current, screenshots.length - 1)];
    if (neighbour) onView(neighbour);
    else onClose();
  }, [index, open, screenshots, onView, onClose]);

  const step = (offset: number) => {
    const next = screenshots[index + offset];
    if (next) onView(next);
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'ArrowLeft') step(-1);
    if (event.key === 'ArrowRight') step(1);
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
    >
      <DialogContent
        onKeyDown={onKeyDown}
        className="sm:max-w-[min(calc(100%-4rem),calc((100svh-11rem)*16/9))]"
      >
        {current && (
          <>
            <DialogHeader className="pr-8">
              <DialogTitle className="truncate">
                {instanceName(current.instanceId)}
              </DialogTitle>
              <DialogDescription className="truncate">
                {formatDate(current.takenAt)} · {formatTime(current.takenAt)} ·{' '}
                {formatBytes(current.size)} · {current.fileName}
              </DialogDescription>
            </DialogHeader>
            <div className="aspect-video w-full border border-border">
              <ScreenshotImage
                key={screenshotKey(current)}
                src={screenshotsApi.imageUrl(current)}
                alt={current.fileName}
                className="object-contain"
              />
            </div>
            <div className="flex items-center gap-2">
              <StepButton
                label={m['app.screenshots.action.previous']()}
                disabled={index === 0}
                onClick={() => step(-1)}
              >
                <CaretLeftIcon />
              </StepButton>
              <StepButton
                label={m['app.screenshots.action.next']()}
                disabled={index === screenshots.length - 1}
                onClick={() => step(1)}
              >
                <CaretRightIcon />
              </StepButton>
              <span className="font-mono text-muted-foreground">
                {m['app.progress']({
                  done: String(index + 1),
                  total: String(screenshots.length),
                })}
              </span>
              <ViewerActions screenshot={current} />
            </div>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}

function StepButton({
  label,
  disabled,
  onClick,
  children,
}: {
  label: string;
  disabled: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <Button
      variant="outline"
      size="icon-sm"
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={onClick}
    >
      {children}
    </Button>
  );
}

function ViewerActions({ screenshot }: { screenshot: Screenshot }) {
  const actions = useScreenshotActions(screenshot);

  return (
    <div className="ml-auto flex gap-2">
      {actions.map(
        ({ id, label, icon: Icon, onSelect, disabled, destructive }) => (
          <Button
            key={id}
            size="sm"
            variant={destructive ? 'destructive' : 'outline'}
            disabled={disabled}
            onClick={onSelect}
          >
            <Icon data-icon="inline-start" />
            {label}
          </Button>
        ),
      )}
    </div>
  );
}
