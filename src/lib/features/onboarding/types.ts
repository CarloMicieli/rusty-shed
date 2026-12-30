import type {
  AppTheme,
  Currency,
  Language,
  MeasureUnit,
  PowerMethod,
  Scale
} from '#lib/bindings.ts';

/** The settings that the welcome asks for */
export interface OnboardingConfig {
  language: Language;
  theme: AppTheme;
  measureUnit: MeasureUnit;
  currency: Currency;
  favouriteScale: Scale;
  powerMethod: PowerMethod;
}
