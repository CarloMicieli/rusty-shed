<script lang="ts">
  import type { Language } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { ThemeValue } from '#lib/types/theme.ts';
  import ChoiceGroup from '../components/ChoiceGroup.svelte';
  import type { OnboardingConfig } from '../onboarding-state.svelte';

  interface Props {
    config: OnboardingConfig;
    disabled?: boolean;
    onLanguageChange: (language: Language) => void;
    onThemeChange: (theme: ThemeValue) => void;
  }

  const { config, disabled = false, onLanguageChange, onThemeChange }: Props = $props();

  // Each language in its own words, to be found whatever the current one is
  const languageOptions: { value: Language; label: string }[] = [
    { value: 'en', label: 'English' },
    { value: 'it', label: 'Italiano' },
    { value: 'de', label: 'Deutsch' },
    { value: 'fr', label: 'Français' }
  ];

  const themeOptions: { value: ThemeValue; label: string }[] = [
    { value: 'system', label: m.settings_theme_system() },
    { value: 'steampunk-light', label: m.settings_theme_light() },
    { value: 'steampunk-dark', label: m.settings_theme_dark() }
  ];
</script>

<div class="space-y-6">
  <ChoiceGroup
    label={m.settings_language_label()}
    name="onboarding-language"
    value={config.language}
    options={languageOptions}
    onSelect={onLanguageChange}
    {disabled}
    class="grid-cols-2 sm:grid-cols-4"
  />
  <ChoiceGroup
    label={m.settings_theme_label()}
    name="onboarding-theme"
    value={config.theme}
    options={themeOptions}
    onSelect={onThemeChange}
    {disabled}
    class="sm:grid-cols-3"
  />
</div>
