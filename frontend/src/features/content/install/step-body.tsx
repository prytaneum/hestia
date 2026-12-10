import type { Dispatch } from 'react';

import type { ContentProject } from '@/api';
import type { WizardAction, WizardState } from './hooks';
import { type Target, targetTakesKind } from './lib';
import { ContentStep } from './steps/content';
import { ReviewStep } from './steps/review';
import { TargetStep } from './steps/target';
import { WorldsStep } from './steps/worlds';

export function StepBody({
  stepId,
  project,
  targets,
  target,
  state,
  dispatch,
  needsWorlds,
  onToggleProject,
}: {
  stepId: string;
  project?: ContentProject;
  targets: Target[];
  target: Target | null;
  state: WizardState;
  dispatch: Dispatch<WizardAction>;
  needsWorlds: boolean;
  onToggleProject: (project: ContentProject, versionId?: string) => void;
}) {
  const { targetId, picked, files, kindFilter, source, versionIds, worlds } =
    state;

  if (stepId === 'target') {
    return (
      <TargetStep
        kind={project?.kind ?? 'mod'}
        targets={targets.filter(
          (t) => project && targetTakesKind(t, project.kind),
        )}
        selectedId={targetId}
        onSelect={(t) => dispatch({ type: 'target', id: t.id })}
      />
    );
  }
  if (stepId === 'content') {
    return (
      target && (
        <ContentStep
          target={target}
          kind={kindFilter}
          onKindChange={(kind) => dispatch({ type: 'kindFilter', kind })}
          source={source}
          onSourceChange={(next) => dispatch({ type: 'source', source: next })}
          picked={picked}
          onToggle={onToggleProject}
          onAddFiles={(files) => dispatch({ type: 'addFiles', files })}
        />
      )
    );
  }
  return (
    <div className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto">
      {stepId === 'worlds' ? (
        <WorldsStep
          instanceId={target?.id ?? ''}
          selected={worlds}
          onToggle={(world, on) => dispatch({ type: 'toggleWorld', world, on })}
        />
      ) : (
        <ReviewStep
          picked={picked}
          files={files}
          versionIds={versionIds}
          onVersion={(ref, id) => dispatch({ type: 'version', ref, id })}
          onRemoveProject={onToggleProject}
          onRemoveFile={(path) => dispatch({ type: 'removeFile', path })}
          onSetFileKind={(path, kind) =>
            dispatch({ type: 'setFileKind', path, kind })
          }
          onSetFileTrack={(path, track) =>
            dispatch({ type: 'setFileTrack', path, track })
          }
          worlds={needsWorlds ? worlds : undefined}
        />
      )}
    </div>
  );
}
