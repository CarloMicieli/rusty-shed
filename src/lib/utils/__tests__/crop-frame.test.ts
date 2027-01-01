import { describe, expect, it } from 'vitest';
import { frameWithRatio, intersection } from '../crop-frame';

const bounds = { x: 100, y: 0, width: 400, height: 300 };

describe('frameWithRatio', () => {
  it('fills the width of a picture that is less wide than the ratio', () => {
    expect(frameWithRatio(2, bounds, bounds)).toEqual({ x: 100, y: 50, width: 400, height: 200 });
  });

  it('fills the height of a picture that is wider than the ratio', () => {
    expect(frameWithRatio(1, bounds, bounds)).toEqual({ x: 150, y: 0, width: 300, height: 300 });
  });

  it('stays around the current frame, without leaving the bounds', () => {
    const near = { x: 300, y: 100, width: 100, height: 120 };
    expect(frameWithRatio(2, near, bounds)).toEqual({ x: 100, y: 60, width: 400, height: 200 });
    const low = { x: 450, y: 280, width: 20, height: 20 };
    expect(frameWithRatio(2, low, bounds)).toEqual({ x: 100, y: 100, width: 400, height: 200 });
  });
});

describe('intersection', () => {
  it('is the part both boxes share', () => {
    const other = { x: 0, y: -50, width: 300, height: 200 };
    expect(intersection(bounds, other)).toEqual({ x: 100, y: 0, width: 200, height: 150 });
  });

  it('is nothing for boxes that are apart', () => {
    expect(intersection(bounds, { x: 600, y: 0, width: 10, height: 10 })).toBeNull();
  });
});
