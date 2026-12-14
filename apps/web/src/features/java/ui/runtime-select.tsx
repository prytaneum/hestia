import type { Runtime } from '@/api/java';
import { OptionSelect } from '@/components/option-select';
import { m } from '@/paraglide/messages.js';

import { majorLabel } from '../model/labels';
import { useJavaRuntimes } from '../queries/runtimes';

const AUTOMATIC = 'automatic';

function runtimeLabel(runtime: Runtime) {
  return `${majorLabel(runtime.major)} · ${runtime.vendor} ${runtime.version} (${runtime.arch})`;
}

export function RuntimeSelect({
  id,
  value,
  onChange,
  disabled,
}: {
  id: string;
  value: string | null;
  onChange: (runtime: string | null) => void;
  disabled?: boolean;
}) {
  const runtimes = useJavaRuntimes().data ?? [];
  const options = [
    { value: AUTOMATIC, label: m['app.instances.settings.runtime_auto']() },
    ...runtimes.map((runtime) => ({
      value: runtime.id,
      label: runtimeLabel(runtime),
    })),
  ];

  return (
    <OptionSelect
      id={id}
      options={options}
      value={value ?? AUTOMATIC}
      disabled={disabled}
      className="w-72 max-w-full"
      onChange={(next) => onChange(next === AUTOMATIC ? null : next)}
    />
  );
}
