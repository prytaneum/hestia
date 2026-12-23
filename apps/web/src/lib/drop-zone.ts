interface Point {
  x: number;
  y: number;
}

export function dropZoneAt({ x, y }: Point): string | null {
  const zone = document
    .elementFromPoint(x, y)
    ?.closest<HTMLElement>('[data-drop-zone]');
  return zone?.dataset.dropZone ?? null;
}

export function placeDragLabel(element: HTMLElement | null, { x, y }: Point) {
  element?.style.setProperty('--drag-x', `${x}px`);
  element?.style.setProperty('--drag-y', `${y}px`);
}
