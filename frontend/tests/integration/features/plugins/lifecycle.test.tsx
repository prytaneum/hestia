import { act, screen } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useWatchdog, WorkerNotice } from '@/features/plugins';
import { Receiver } from '@/features/plugins/receiver';
import {
  KILL_WINDOW_MS,
  PING_MS,
  SILENCE_MS,
} from '@/features/plugins/watchdog';
import { channels } from '@/mock/channels';
import { m } from '@/paraglide/messages.js';
import { renderWithProviders, resetQueryCache } from '../../../support';
import { type FakeFrame, fakeFrame } from '../../../support/frame';

const PLUGIN = 'restart-guard';

function Harness({ frame, receiver }: { frame: FakeFrame; receiver: Receiver }) {
  const { phase, restart, resume } = useWatchdog(frame, PLUGIN, 'digest', () =>
    receiver.remount(),
  );
  return (
    <WorkerNotice
      plugin="Restart Guard"
      phase={phase}
      onRestart={restart}
      onResume={resume}
    />
  );
}

const settle = () =>
  act(async () => {
    await new Promise((resolve) => setTimeout(resolve, 0));
  });

async function until(done: () => boolean) {
  for (let turns = 0; turns < 50 && !done(); turns++) await settle();
  expect(done()).toBe(true);
}

const elapse = (ms: number) => act(() => vi.advanceTimersByTime(ms));

const UNTIL_KILLED = SILENCE_MS + PING_MS;

const renders = (frame: FakeFrame) =>
  frame.posted.filter((message) => message.type === 'render').length;

function open() {
  const frame = fakeFrame();
  const receiver = new Receiver(frame, 'Restart Guard');
  receiver.mount('r1', 'page', 'home', null);
  const view = renderWithProviders(<Harness frame={frame} receiver={receiver} />);
  return { frame, view };
}

const stored = () => channels['plugin.ui.state']?.({ id: PLUGIN });

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'Date'] });
});

afterEach(async () => {
  vi.useRealTimers();
  await channels['plugin.ui.set-state']?.({ id: PLUGIN, paused: false });
  resetQueryCache();
});

describe('a plugin module that stops answering', () => {
  it('is killed and replaced once, then left to the user, and the third kill pauses the plugin across an app restart', async () => {
    const { frame, view } = open();
    await until(() => frame.started.length === 1);

    frame.loop();
    elapse(UNTIL_KILLED);
    expect(frame.terminated).toBe(false);
    expect(frame.started).toHaveLength(2);
    expect(renders(frame)).toBe(2);
    expect(
      screen.getByText(m['plugin.ui.unresponsive']({ plugin: 'Restart Guard' })),
    ).toBeDefined();

    frame.loop();
    elapse(UNTIL_KILLED);
    expect(frame.terminated).toBe(true);
    expect(frame.started).toHaveLength(2);
    elapse(60_000);
    expect(frame.started).toHaveLength(2);

    await userEvent.click(
      screen.getByRole('button', { name: m['plugin.ui.restart']() }),
    );
    expect(frame.started).toHaveLength(3);
    expect(frame.terminated).toBe(false);
    elapse(PING_MS);
    await settle();
    expect(screen.queryByRole('alert')).toBeNull();

    frame.loop();
    elapse(UNTIL_KILLED);
    expect(frame.terminated).toBe(true);
    await until(() => stored()?.paused === true);
    await screen.findByRole('button', { name: m['plugin.ui.resume']() });

    view.unmount();
    resetQueryCache();
    const restarted = open();
    await screen.findByRole('button', { name: m['plugin.ui.resume']() });
    expect(restarted.frame.started).toHaveLength(0);

    await userEvent.click(
      screen.getByRole('button', { name: m['plugin.ui.resume']() }),
    );
    await until(() => restarted.frame.started.length === 1);
    expect(stored()?.paused).toBe(false);
    expect(screen.queryByRole('alert')).toBeNull();
  });

  it('is replaced at once when its frame reports silence', async () => {
    const { frame } = open();
    await until(() => frame.started.length === 1);

    act(() => frame.silence());

    expect(frame.started).toHaveLength(2);
    expect(renders(frame)).toBe(2);
  });

  it('is not killed for a clock that jumped, nor credited with a pong from before its hello', async () => {
    const { frame } = open();
    await until(() => frame.started.length === 1);
    elapse(PING_MS);
    await settle();

    vi.setSystemTime(Date.now() + 10 * SILENCE_MS);
    elapse(PING_MS);
    await settle();
    expect(frame.terminated).toBe(false);
    expect(frame.started).toHaveLength(1);

    frame.loop();
    elapse(UNTIL_KILLED);
    expect(frame.started).toHaveLength(2);
    frame.loop();
    act(() => frame.send({ type: 'pong' }));
    elapse(UNTIL_KILLED);
    expect(frame.terminated).toBe(true);
    expect(frame.started).toHaveLength(2);
  });

  it('is not paused by kills spread over more than ten minutes', async () => {
    const { frame } = open();
    await until(() => frame.started.length === 1);

    for (let kills = 0; kills < 4; kills++) {
      frame.loop();
      elapse(UNTIL_KILLED);
      elapse(KILL_WINDOW_MS);
    }
    await settle();
    expect(
      screen.queryByRole('button', { name: m['plugin.ui.resume']() }),
    ).toBeNull();
    expect(stored()?.paused).toBe(false);
  });
});
