import { describe, expect, it } from 'vitest';
import {
  hasTraction,
  isTractionSlot,
  toggledTractionOverride
} from '$lib/features/train-formations/domain/traction';
import { makeElement, makePrototype } from '../fixtures';

describe('train-formations traction domain', () => {
  it('returns false for an empty composition', () => {
    expect(hasTraction([])).toBe(false);
  });

  it('returns false for a coach-only slot', () => {
    expect(
      isTractionSlot(
        makeElement({
          prototype: makePrototype({ specification_type: 'PASSENGER_CAR', is_motorized: false })
        })
      )
    ).toBe(false);
  });

  it('counts a locomotive as traction', () => {
    expect(isTractionSlot(makeElement())).toBe(true);
  });

  it('counts a power car as traction', () => {
    expect(
      isTractionSlot(
        makeElement({
          prototype: makePrototype({ specification_type: 'LOCOMOTIVE', series_code: 'RAe TEE II' })
        })
      )
    ).toBe(true);
  });

  it('excludes default dummy motorized units', () => {
    expect(
      isTractionSlot(
        makeElement({
          prototype: makePrototype({ default_is_dummy: true })
        })
      )
    ).toBe(false);
  });

  it('force-includes a coach when override is 1', () => {
    expect(
      isTractionSlot(
        makeElement({
          prototype: makePrototype({ specification_type: 'PASSENGER_CAR', is_motorized: false }),
          traction_override: 1
        })
      )
    ).toBe(true);
  });

  it('force-excludes a locomotive when override is -1', () => {
    expect(isTractionSlot(makeElement({ traction_override: -1 }))).toBe(false);
  });

  it('returns false when all elements are force-excluded', () => {
    expect(
      hasTraction([
        makeElement({ id: 'a', traction_override: -1 }),
        makeElement({
          id: 'b',
          prototype: makePrototype({ specification_type: 'LOCOMOTIVE' }),
          traction_override: -1
        })
      ])
    ).toBe(false);
  });

  it('returns true when any element provides traction', () => {
    expect(
      hasTraction([
        makeElement({
          id: 'coach',
          prototype: makePrototype({ specification_type: 'PASSENGER_CAR', is_motorized: false })
        }),
        makeElement({ id: 'loco' })
      ])
    ).toBe(true);
  });

  it('keeps a non-motorized unit excluded without overrides', () => {
    expect(
      isTractionSlot(
        makeElement({
          prototype: makePrototype({ specification_type: 'FREIGHT_CAR', is_motorized: false })
        })
      )
    ).toBe(false);
  });

  it('force-includes a dummy locomotive when override is 1', () => {
    expect(
      isTractionSlot(
        makeElement({
          prototype: makePrototype({ default_is_dummy: true }),
          traction_override: 1
        })
      )
    ).toBe(true);
  });
});

describe('toggledTractionOverride', () => {
  const locomotive = makePrototype({ is_motorized: true });
  const coach = makePrototype({ is_motorized: false, specification_type: 'PASSENGER_CAR' });

  it.each([
    ['excludes a locomotive', locomotive, 0, -1],
    ['counts an excluded locomotive again', locomotive, -1, 0],
    ['counts a motorized coach', coach, 0, 1],
    ['stops counting a coach', coach, 1, 0]
  ])('%s', (_, prototype, traction_override, expected) => {
    expect(toggledTractionOverride(makeElement({ prototype, traction_override }))).toBe(expected);
  });
});
