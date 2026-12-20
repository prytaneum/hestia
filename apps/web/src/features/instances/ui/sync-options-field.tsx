import { useState } from 'react';

import { OptionSelect } from '@/components/option-select';
import { Input } from '@/components/ui/input';
import { Slider } from '@/components/ui/slider';
import { m } from '@/paraglide/messages.js';

import { languageOptions } from '../model/game-languages';
import type { OptionControl, SliderControl } from '../model/game-options';
import {
  formatSlider,
  sliderPosition,
  sliderValue,
} from '../model/option-slider';
import { KeyBindField } from './sync-options-key';

interface FieldProps {
  id: string;
  value: string;
  disabled: boolean;
  onChange: (value: string) => void;
}

export function OptionField({
  control,
  ...field
}: FieldProps & { control: OptionControl }) {
  switch (control.kind) {
    case 'slider':
      return <SliderField key={field.value} control={control} {...field} />;
    case 'key':
      return <KeyBindField {...field} />;
    case 'text':
      return <TextField key={field.value} {...field} />;
    case 'language':
      return <OptionSelect {...field} options={languageOptions(field.value)} />;
    case 'toggle':
      return (
        <OptionSelect
          {...field}
          options={[
            { value: 'true', label: m['app.instances.sync.on']() },
            { value: 'false', label: m['app.instances.sync.off']() },
          ]}
        />
      );
    case 'select':
      return (
        <OptionSelect
          {...field}
          options={Object.entries(control.choices).map(([value, choice]) => ({
            value,
            label: m[`app.instances.sync.choice.${choice}`](),
          }))}
        />
      );
  }
}

function SliderField({
  id,
  control,
  value,
  disabled,
  onChange,
}: FieldProps & { control: SliderControl }) {
  const [position, setPosition] = useState(() =>
    sliderPosition(control, value),
  );

  return (
    <div className="flex w-48 items-center gap-3">
      <Slider
        id={id}
        min={control.min}
        max={control.max}
        step={control.step}
        value={[position]}
        disabled={disabled}
        onValueChange={(next) => setPosition(first(next))}
        onValueCommitted={(next) => onChange(sliderValue(control, first(next)))}
      />
      <output className="w-20 shrink-0 text-right font-mono">
        {formatSlider(control, position)}
      </output>
    </div>
  );
}

function TextField({ id, value, disabled, onChange }: FieldProps) {
  const [draft, setDraft] = useState(value);
  const commit = () => {
    if (draft !== value) onChange(draft);
  };

  return (
    <Input
      id={id}
      className="w-48 font-mono"
      value={draft}
      disabled={disabled}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === 'Enter') commit();
      }}
    />
  );
}

function first(value: number | readonly number[]): number {
  return typeof value === 'number' ? value : value[0];
}
