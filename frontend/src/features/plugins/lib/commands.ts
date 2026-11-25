import type { CommandSpec } from '@/api';

export type CommandDraft = Record<string, string | boolean>;

/** The JSON object `plugin.run` takes; absent while a required argument is empty or unchecked, or an integer is not one. */
export function commandArgs(
  spec: CommandSpec,
  draft: CommandDraft,
): string | undefined {
  const args: Record<string, string | number | boolean> = {};
  for (const arg of spec.args) {
    const value = draft[arg.name];
    if (arg.kind === 'boolean') {
      if (value === true) args[arg.name] = true;
      else if (arg.required) return undefined;
      continue;
    }
    const text = typeof value === 'string' ? value : '';
    if (text.trim() === '') {
      if (arg.required) return undefined;
      continue;
    }
    if (arg.kind === 'integer') {
      const number = Number(text);
      if (!/^[+-]?\d+$/.test(text) || !Number.isSafeInteger(number)) {
        return undefined;
      }
      args[arg.name] = number;
    } else {
      args[arg.name] = text;
    }
  }
  return JSON.stringify(args);
}
