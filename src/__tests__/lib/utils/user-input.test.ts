import { describe, expect, it } from 'vitest';
import { parseCents } from '#lib/utils/user-input.ts';

describe('parseCents', () => {
  it.each([
    ['0', 0],
    ['5', 500],
    ['-5', -500],
    ['-0', 0],
    ['1234', 123400],
    ['10.5', 1050],
    ['10,5', 1050],
    ['.5', 50],
    ['12.', 1200],
    ['0,99', 99],
    ['1234,56', 123456],
    ['19.99', 1999]
  ])('reads the plain number %j', (text, cents) => {
    expect(parseCents(text)).toBe(cents);
  });

  it.each([
    ['1.234,56', 123456],
    ['1,234.56', 123456],
    ['1.299,00', 129900],
    ['1.250,5', 125050],
    ['1 234,56', 123456],
    ['1 234.56', 123456],
    ['1\u00a0234,56', 123456],
    ['1\u202f234,56', 123456],
    ["1'234.56", 123456],
    ["1'234,56", 123456],
    ['1’234.56', 123456],
    ['1.234.567,89', 123456789],
    ['1,234,567.89', 123456789],
    ['1 234 567', 123456700],
    ['1.234.567', 123456700],
    ['-1.234,56', -123456]
  ])('reads the thousands separators of %j', (text, cents) => {
    expect(parseCents(text)).toBe(cents);
  });

  it.each([
    ['1.299', 129900],
    ['1,299', 129900],
    ['1 299', 129900],
    ["12'345", 1234500]
  ])('takes the three digits after the only separator of %j for thousands', (text, cents) => {
    expect(parseCents(text)).toBe(cents);
  });

  it.each([
    ['€ 1.234,56', 123456],
    ['1.234,56 €', 123456],
    ['1.234,56\u00a0€', 123456],
    ['$1,234.56', 123456],
    ['-£5.00', -500],
    ['€ -5,00', -500],
    ['−5', -500],
    ["CHF 1'299.–", 129900],
    ['Fr. 1299.-', 129900],
    ['EUR 1.299,-', 129900],
    ['1299 eur', 129900]
  ])('leaves out the currency of %j', (text, cents) => {
    expect(parseCents(text)).toBe(cents);
  });

  it.each(['', '  ', '\u00a0'])('reads %j as no amount', (text) => {
    expect(parseCents(text)).toBeNull();
  });

  it.each([
    'abc',
    '€',
    '.',
    '-',
    '1e3',
    '12abc',
    '0.299',
    '0,2990',
    '1.2345',
    '1234.567',
    '1234,567.89',
    '1.23.45',
    '1.234.56',
    '1,234,56',
    '1.234,567.89',
    '1.234 567,89',
    '1..234',
    '1.234,567',
    '12 34',
    '5-',
    '--5',
    '-€-5',
    '€10 - €20',
    '1.299,00 1.199,00',
    '99999999999999999999'
  ])('refuses %j instead of guessing', (text) => {
    expect(parseCents(text)).toBeNaN();
  });
});
