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
    expect(trackProductForm(product, 'it')).toEqual({
      manufacturerId: 'roco',
      productCode: '42410',
      description: 'Straight 42410',
      details: '',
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
    const form = trackProductForm(product, 'it');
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
    const form = trackProductForm(product, 'it');
    expect(toUpdateTrackProductArgs(form, product, 'it').description).toBeNull();
    form.description = ' Binario ';
    expect(toUpdateTrackProductArgs(form, product, 'it')).toMatchObject({
      trackId: 'trn:track:42410',
      lang: 'it',
      description: 'Binario',
      length: { Millimeters: '111.06' }
    });
  });

  it('sends the details only when they changed, and an empty text to remove them', () => {
    const own = { ...product, details: 'Riga 1\nRiga 2', details_language: 'it' as const };
    const form = trackProductForm(own, 'it');
    expect(form.details).toBe('Riga 1\nRiga 2');
    expect(toUpdateTrackProductArgs(form, own, 'it').details).toBeNull();
    expect(toUpdateTrackProductArgs({ ...form, details: ' ' }, own, 'it').details).toBe('');
    expect(toUpdateTrackProductArgs({ ...form, details: 'Nuovo ' }, own, 'it').details).toBe(
      'Nuovo'
    );
  });

  it('leaves out the details that are in another language', () => {
    const other = { ...product, details: 'Line', details_language: 'en' as const };
    const form = trackProductForm(other, 'it');
    expect(form.details).toBe('');
    expect(toUpdateTrackProductArgs(form, other, 'it').details).toBeNull();
  });
});
