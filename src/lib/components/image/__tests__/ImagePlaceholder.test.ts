import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { describe, expect, it } from 'vitest';
import ImagePlaceholder from '../ImagePlaceholder.svelte';

describe('ImagePlaceholder', () => {
  it('says that there is no image, with a decorative icon', () => {
    const { container } = render(ImagePlaceholder);
    expect(screen.getByText('No image available')).toBeInTheDocument();
    expect(container.querySelector('svg')).toHaveAttribute('aria-hidden', 'true');
  });

  it('shows another text when given', () => {
    render(ImagePlaceholder, { text: 'Drop it here' });
    expect(screen.getByText('Drop it here')).toBeInTheDocument();
    expect(screen.queryByText('No image available')).not.toBeInTheDocument();
  });

  it('leaves out the text when compact, but not the actions', () => {
    const children = createRawSnippet(() => ({ render: () => '<button>Upload</button>' }));
    render(ImagePlaceholder, { compact: true, children });
    expect(screen.queryByText('No image available')).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Upload' })).toBeInTheDocument();
  });
});
