import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// Vitest gives nothing for an imported stylesheet
const dark = readFileSync('src/lib/themes/steampunk-dark.css', 'utf8');

type Color = [number, number, number];

/** Reads a token given as `hsl(h s% l%)`, as fractions of red, green and blue */
function token(css: string, name: string): Color {
  const value = new RegExp(`--${name}:\\s*hsl\\(([\\d.]+) ([\\d.]+)% ([\\d.]+)%\\)`).exec(css);
  if (!value) throw new Error(`--${name} is not a plain hsl colour`);
  const [hue, saturation, lightness] = value.slice(1).map(Number);
  const s = saturation / 100;
  const l = lightness / 100;
  const channel = (offset: number) => {
    const k = (offset + hue / 30) % 12;
    return l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
  };
  return [channel(0), channel(8), channel(4)];
}

function luminance(color: Color): number {
  const [red, green, blue] = color.map((value) =>
    value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
  );
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

function contrast(one: Color, other: Color): number {
  const [low, high] = [luminance(one), luminance(other)].sort((a, b) => a - b);
  return (high + 0.05) / (low + 0.05);
}

/** A color painted over another with some opacity, as `bg-destructive/10` does */
function over(top: Color, bottom: Color, opacity: number): Color {
  const mix = (index: number) => top[index] * opacity + bottom[index] * (1 - opacity);
  return [mix(0), mix(1), mix(2)];
}

/** WCAG AA for normal text */
const AA = 4.5;

describe('contrast of the dark theme', () => {
  const destructive = token(dark, 'destructive');

  it.each(['background', 'card', 'popover', 'muted'])('has readable error texts on %s', (name) => {
    const surface = token(dark, name);

    expect(contrast(destructive, surface)).toBeGreaterThanOrEqual(AA);
    expect(contrast(destructive, over(destructive, surface, 0.1))).toBeGreaterThanOrEqual(AA);
  });

  it('has readable texts on destructive buttons, also when hovered', () => {
    const text = token(dark, 'destructive-foreground');

    expect(contrast(text, destructive)).toBeGreaterThanOrEqual(AA);
    expect(
      contrast(text, over(destructive, token(dark, 'background'), 0.9))
    ).toBeGreaterThanOrEqual(AA);
  });
});
