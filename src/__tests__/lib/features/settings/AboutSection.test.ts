import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({ getAppInfo: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import { AboutSection } from '#lib/features/settings/index.ts';

const info = {
  version: '1.2.3',
  authors: ['Ada Lovelace'],
  description: 'An app for collectors',
  license: 'Apache-2.0'
};

const details = async () => {
  const labels = await screen.findAllByRole('term');
  return labels.map((label) => [label.textContent, label.nextElementSibling?.textContent]);
};

describe('AboutSection', () => {
  beforeEach(() => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.getAppInfo.mockReset().mockResolvedValue(info);
  });

  it('shows the details of the app', async () => {
    render(AboutSection);

    expect(await details()).toEqual([
      ['Version', '1.2.3'],
      ['Author', 'Ada Lovelace'],
      ['License', 'Apache-2.0']
    ]);
    expect(screen.getByRole('heading', { name: 'Rusty Shed' })).toBeInTheDocument();
    expect(screen.getByText('An app for collectors')).toHaveAttribute('lang', 'en');
  });

  it('names every author', async () => {
    commands.getAppInfo.mockResolvedValue({
      ...info,
      authors: ['Ada Lovelace', 'Charles Babbage']
    });
    render(AboutSection);

    expect(await details()).toContainEqual(['Authors', 'Ada Lovelace, Charles Babbage']);
  });

  it('offers to try again when the details cannot be read', async () => {
    commands.getAppInfo.mockRejectedValueOnce(new Error('boom'));
    render(AboutSection);

    expect(await screen.findByRole('alert')).toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button'));

    expect(await screen.findByText('1.2.3')).toBeInTheDocument();
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });
});
