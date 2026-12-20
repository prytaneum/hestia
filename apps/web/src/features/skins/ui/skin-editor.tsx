import { useState } from 'react';
import { z } from 'zod';

import type { SkinVariant } from '@/api/skins';
import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogTitle,
} from '@/components/ui/dialog';
import {
  Field,
  FieldDescription,
  FieldGroup,
  FieldLabel,
} from '@/components/ui/field';
import { m } from '@/paraglide/messages.js';

import type { Facing } from '../model/figure';
import { useAddSkin, useUpdateSkin } from '../queries/wardrobe';
import { type SkinDialog, useSkinDialog } from '../store';
import { PlayerCanvas } from './player-canvas';
import { TurnButton } from './turn-button';
import { VariantToggle } from './variant-toggle';

type EditorTarget = Exclude<SkinDialog, { kind: 'remove' }>;

const PREVIEW_INSET = { top: 24, bottom: 48 };

const schema = z.object({
  name: z
    .string()
    .trim()
    .min(1, { error: m['app.skins.editor.name_required'] }),
  variant: z.custom<SkinVariant>(),
});

export function SkinEditor({
  cape,
  onAdded,
  onPickFile,
}: {
  cape: string | undefined;
  onAdded: () => void;
  onPickFile: () => void;
}) {
  const { isOpen, dialog, close } = useSkinDialog();
  if (!dialog || dialog.kind === 'remove') return null;

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && close()}>
      <DialogContent className="p-0 sm:max-w-2xl">
        <EditorForm
          key={dialog.kind === 'add' ? dialog.file.texture : dialog.skin.key}
          target={dialog}
          cape={cape}
          onAdded={onAdded}
          onPickFile={onPickFile}
          onClose={close}
        />
      </DialogContent>
    </Dialog>
  );
}

function EditorForm({
  target,
  cape,
  onAdded,
  onPickFile,
  onClose,
}: {
  target: EditorTarget;
  cape: string | undefined;
  onAdded: () => void;
  onPickFile: () => void;
  onClose: () => void;
}) {
  const [facing, setFacing] = useState<Facing>('front');
  const add = useAddSkin();
  const update = useUpdateSkin();
  const adding = target.kind === 'add';
  const { name, texture } = adding ? target.file : target.skin;
  const pending = add.isPending || update.isPending;

  const form = useAppForm({
    defaultValues: {
      name,
      variant: adding ? target.variant : target.skin.variant,
    },
    validators: { onSubmit: schema },
    onSubmit: ({ value }) =>
      adding
        ? add.mutate(
            { ...value, path: target.path },
            {
              onSuccess: () => {
                onAdded();
                onClose();
              },
            },
          )
        : update.mutate(
            { ...value, key: target.skin.key },
            { onSuccess: onClose },
          ),
  });

  return (
    <form
      className="grid h-112 max-h-[calc(100dvh-2rem)] grid-cols-2"
      onSubmit={(event) => {
        event.preventDefault();
        form.handleSubmit();
      }}
    >
      <div className="relative border-r border-border bg-background">
        <form.Subscribe selector={(state) => state.values.variant}>
          {(variant) => (
            <PlayerCanvas
              className="absolute inset-0"
              inset={PREVIEW_INSET}
              figures={[{ id: 'draft', variant, texture, cape }]}
              selected="draft"
              facing={facing}
            />
          )}
        </form.Subscribe>
        <TurnButton
          facing={facing}
          onTurn={setFacing}
          className="absolute bottom-3 left-3"
        />
      </div>

      <div className="flex min-w-0 flex-col gap-6 p-5">
        <DialogTitle>
          {adding ? m['app.skins.add']() : m['app.skins.editor.edit_title']()}
        </DialogTitle>
        <FieldGroup>
          <form.AppField name="name">
            {(field) => (
              <field.TextField
                id="skin-name"
                autoFocus
                label={m['app.skins.editor.name']()}
              />
            )}
          </form.AppField>
          <form.Field name="variant">
            {(field) => (
              <Field>
                <FieldLabel>{m['app.skins.editor.arms']()}</FieldLabel>
                <VariantToggle
                  className="w-full"
                  value={field.state.value}
                  onChange={field.handleChange}
                />
                <FieldDescription>
                  {adding
                    ? m['app.skins.editor.arms_detected']()
                    : m['app.skins.editor.arms_edit']()}
                </FieldDescription>
              </Field>
            )}
          </form.Field>
        </FieldGroup>

        <ErrorText error={add.error ?? update.error} />

        <DialogFooter className="mt-auto items-center">
          {adding && (
            <Button
              type="button"
              variant="ghost"
              className="mr-auto -ml-2.5 text-muted-foreground"
              disabled={pending}
              onClick={onPickFile}
            >
              {m['app.skins.editor.other_file']()}
            </Button>
          )}
          <Button type="submit" variant="ember" disabled={pending}>
            {pending
              ? m['app.status.saving']()
              : adding
                ? m['app.skins.editor.submit']()
                : m['app.action.save']()}
          </Button>
        </DialogFooter>
      </div>
    </form>
  );
}
