export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * The largest frame with a ratio that fits in the bounds. It stays around the center of the current
 * frame, as far as the bounds allow.
 */
export function frameWithRatio(ratio: number, current: Box, bounds: Box): Box {
  const width = Math.min(bounds.width, bounds.height * ratio);
  const height = width / ratio;
  const place = (center: number, size: number, start: number, room: number) =>
    Math.min(Math.max(center - size / 2, start), start + room - size);
  return {
    x: place(current.x + current.width / 2, width, bounds.x, bounds.width),
    y: place(current.y + current.height / 2, height, bounds.y, bounds.height),
    width,
    height
  };
}

/** The part that two boxes share, or null when they are apart */
export function intersection(a: Box, b: Box): Box | null {
  const [x, y] = [Math.max(a.x, b.x), Math.max(a.y, b.y)];
  const width = Math.min(a.x + a.width, b.x + b.width) - x;
  const height = Math.min(a.y + a.height, b.y + b.height) - y;
  return width > 0 && height > 0 ? { x, y, width, height } : null;
}
