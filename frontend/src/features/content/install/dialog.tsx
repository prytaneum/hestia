import type { ContentKind, ContentProject } from '@/api';
import { contentIcon, entryIcon } from '@/components/display/icons';
import { AppDialog, DialogBody } from '@/components/layout/dialog';
import { selectionKey } from '@/features/content/lib';
import { m } from '@/paraglide/messages.js';
import { WizardFooter } from './footer';
import { TargetCtx, useInstallWizard } from './hooks';
import { useCloseOnNavigate } from './hooks/use-close-on-navigate';
import { useInitialFiles } from './hooks/use-initial-files';
import { useInstall } from './hooks/use-install';
import { type Target, useTargets } from './lib';
import { InstallProgress } from './progress';
import { StepBody } from './step-body';

export function ContentInstallDialog({
  project,
  pinnedVersion,
  entry,
  files: initialFiles,
  open,
  onOpenChange,
}: {
  project?: ContentProject;
  pinnedVersion?: string;
  entry?: Target;
  files?: string[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const mode: 'browse' | 'entry' = project ? 'browse' : 'entry';
  useCloseOnNavigate(open, onOpenChange);
  const targets = useTargets();

  const [state, dispatch] = useInstallWizard({
    open,
    entryId: entry?.id ?? '',
    project,
    versionId: pinnedVersion,
  });
  const { step, targetId, picked, files, worlds, installing, error } = state;

  useInitialFiles(open, initialFiles, dispatch);

  const target = targets.find((t) => t.id === targetId) ?? entry ?? null;
  const selectedCount = picked.length + files.length;
  const fileKinds = files
    .map((f) => f.kind)
    .filter((k): k is ContentKind => k !== undefined);
  const selectedKinds = [
    ...new Set([...picked.map((p) => p.kind), ...fileKinds]),
  ];
  const filesReady = files.every((f) => f.valid && f.kind !== undefined);
  const needsWorlds =
    selectedKinds.includes('data_pack') && target?.type === 'instance';

  const { install, progress } = useInstall({
    open,
    target,
    state,
    dispatch,
    kinds: selectedKinds,
    needsWorlds,
    onInstalled: () => onOpenChange(false),
  });

  const toggleProject = (p: ContentProject, versionId?: string) => {
    dispatch({ type: 'toggleProject', project: p });
    if (versionId) {
      dispatch({ type: 'version', ref: selectionKey(p), id: versionId });
    }
  };

  const pickStep = mode === 'browse' ? 'target' : 'content';
  const steps: string[] = needsWorlds
    ? [pickStep, 'worlds', 'review']
    : [pickStep, 'review'];
  const stepId = steps[Math.min(step, steps.length - 1)];

  const Icon =
    mode === 'browse' && project
      ? contentIcon(project.kind)
      : entryIcon(entry?.type ?? 'instance');
  const title =
    mode === 'browse'
      ? m['content.install_title']({ name: project?.title ?? '' })
      : m['content.add_to_title']({ name: entry?.name ?? '' });

  const hint = installing
    ? m['content.installing']()
    : stepId === 'target'
      ? m['content.hint.target']()
      : stepId === 'content'
        ? m['content.hint.content']()
        : stepId === 'worlds'
          ? m['content.hint.worlds']()
          : m['content.hint.review']();

  const canAdvance =
    stepId === 'target'
      ? !!targetId
      : stepId === 'content'
        ? selectedCount > 0
        : stepId === 'worlds'
          ? worlds.length > 0
          : selectedCount > 0 && filesReady;

  return (
    <TargetCtx.Provider value={target}>
      <AppDialog
        open={open}
        onOpenChange={(o) => {
          if (!installing) onOpenChange(o);
        }}
        size="xl"
        height="tall"
        icon={Icon}
        title={title}
        description={hint}
      >
        {installing ? (
          <InstallProgress progress={progress} />
        ) : (
          <>
            <DialogBody className="flex flex-col overflow-hidden">
              <StepBody
                stepId={stepId}
                project={project}
                targets={targets}
                target={target}
                state={state}
                dispatch={dispatch}
                needsWorlds={needsWorlds}
                onToggleProject={toggleProject}
              />
              {error && (
                <p className="mt-3 shrink-0 px-1 text-xs text-destructive">
                  {error}
                </p>
              )}
            </DialogBody>

            <WizardFooter
              steps={steps}
              step={step}
              canAdvance={canAdvance}
              selectedCount={mode === 'entry' ? selectedCount : undefined}
              onCancel={() => onOpenChange(false)}
              onStepChange={(next) => dispatch({ type: 'step', step: next })}
              onInstall={install}
            />
          </>
        )}
      </AppDialog>
    </TargetCtx.Provider>
  );
}
