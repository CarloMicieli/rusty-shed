import { describe, expect, it } from 'vitest';
import {
  toTrackProductArgs,
  toUpdateTrackProductArgs,
  trackProductForm
} from '#lib/features/track-inventory/utils/track-product-form.ts';
import { makeTrackItem } from './fixtures';

const product = {
  ...makeTrackItem('42410', 0, 0).track_product,
  length: { Millimeters: '111.06' },
  scale: 'TT' as const
};

describe('track-product-form', () => {
  it('fills the form with a product, keeping decimals and unknown measures', () => {
    expect(trackProductForm(product)).toEqual({
      manufacturerId: 'roco',
      productCode: '42410',
      description: 'Straight 42410',
      trackType: 'STRAIGHT',
      trackCode: 'CODE_83',
      withRoadbed: false,
      length: 111.06,
      radius: null,
      scale: 'TT',
      powerMethod: ''
    });
  });

  it('sends the scale and the power method, and nothing when they are not known', () => {
    const form = trackProductForm(product);
    expect(toUpdateTrackProductArgs(form, product, 'it')).toMatchObject({
      scale: 'TT',
      powerMethod: null
    });
    expect(toTrackProductArgs({ ...form, scale: '', powerMethod: 'AC' }, 'en')).toMatchObject({
      scale: null,
      powerMethod: 'AC'
    });
  });

  it('sends the description only when it changed', () => {
    const form = trackProductForm(product);
    expect(toUpdateTrackProductArgs(form, product, 'it').description).toBeNull();
    form.description = ' Binario ';
    expect(toUpdateTrackProductArgs(form, product, 'it')).toMatchObject({
      trackId: 'trn:track:42410',
      lang: 'it',
      description: 'Binario',
      length: { Millimeters: '111.06' }
    });
  });
});
