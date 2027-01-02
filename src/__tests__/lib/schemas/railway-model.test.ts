import { describe, it, expect } from 'vitest';
import {
  powerMethodSchema,
  scaleSchema,
  categorySchema,
  controlSchema
} from '#lib/schemas/railway-model.ts';

describe('railway-model schemas', () => {
  describe('enum schemas', () => {
    describe('powerMethodSchema', () => {
      it('accepts valid power methods', () => {
        expect(powerMethodSchema.parse('AC')).toBe('AC');
        expect(powerMethodSchema.parse('DC')).toBe('DC');
        expect(powerMethodSchema.parse('TRIX_EXPRESS')).toBe('TRIX_EXPRESS');
      });

      it('rejects invalid power methods', () => {
        expect(() => powerMethodSchema.parse('INVALID')).toThrow();
        expect(() => powerMethodSchema.parse('ac')).toThrow();
      });
    });

    describe('scaleSchema', () => {
      it('accepts valid scales', () => {
        expect(scaleSchema.parse('H0')).toBe('H0');
        expect(scaleSchema.parse('N')).toBe('N');
        expect(scaleSchema.parse('Z')).toBe('Z');
        expect(scaleSchema.parse('G')).toBe('G');
        expect(scaleSchema.parse('1')).toBe('1');
        expect(scaleSchema.parse('0')).toBe('0');
        expect(scaleSchema.parse('00')).toBe('00');
      });

      it('rejects invalid scales', () => {
        expect(() => scaleSchema.parse('HO')).toThrow();
        expect(() => scaleSchema.parse('Invalid')).toThrow();
      });
    });

    describe('categorySchema', () => {
      it('accepts valid categories', () => {
        expect(categorySchema.parse('LOCOMOTIVES')).toBe('LOCOMOTIVES');
        expect(categorySchema.parse('FREIGHT_CARS')).toBe('FREIGHT_CARS');
      });

      it('rejects invalid categories', () => {
        expect(() => categorySchema.parse('TRAINS')).toThrow();
      });
    });

    describe('controlSchema', () => {
      it('accepts valid control types', () => {
        expect(controlSchema.parse('DCC_READY')).toBe('DCC_READY');
        expect(controlSchema.parse('NO_DCC')).toBe('NO_DCC');
      });

      it('rejects invalid control types', () => {
        expect(() => controlSchema.parse('UNKNOWN')).toThrow();
      });
    });
  });
});
