import type { AppTheme, Language, MeasureUnit, PowerMethod, Scale } from '#lib/bindings.ts';

/** The settings that the welcome asks for */
export interface OnboardingConfig {
  language: Language;
  theme: AppTheme;
  measureUnit: MeasureUnit;
  favouriteScale: Scale;
  powerMethod: PowerMethod;
}
