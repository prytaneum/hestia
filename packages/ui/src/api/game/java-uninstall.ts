// Generated from the WIT by cargo xtask wire. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:game');

export function uninstall(major: number): Promise<void> {
  return invoke(table, 'hestia:game/java-uninstall', 'uninstall', [major]) as Promise<void>;
}
