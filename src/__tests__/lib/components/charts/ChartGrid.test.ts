import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import ChartGrid from '#lib/components/charts/ChartGrid.svelte';

const scale = { max: 200, ticks: [0, 100, 200] };

describe('ChartGrid', () => {
  it('draws a line at the height of each value', () => {
    const { container } = render(ChartGrid, { scale });
    const lines = [...container.querySelectorAll<HTMLElement>('[data-grid-line]')];
    expect(lines.map((line) => line.style.bottom)).toEqual(['0%', '50%', '100%']);
    expect(container.querySelector('span')).toBeNull();
  });

  it('labels the lines when asked to', () => {
    render(ChartGrid, { scale, formatLabel: (value: number) => `v${value}` });
    expect(screen.getByText('v0')).toBeInTheDocument();
    expect(screen.getByText('v100')).toBeInTheDocument();
    expect(screen.getByText('v200')).toBeInTheDocument();
  });
});
