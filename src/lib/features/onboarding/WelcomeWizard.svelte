<script lang="ts">
  /** The first screen of a new installation: preferences, then how the collection begins. */
  import { tick, untrack } from 'svelte';
  import type { Language } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getToastMessage } from '#lib/services/errors.ts';
  import { saveOnboardingSettings } from '#lib/services/settings.ts';
  import { applyLanguage, localeState } from '#lib/stores/locale.svelte.ts';
  import { themeState } from '#lib/stores/themeStore.svelte.ts';
  import type { ThemeValue } from '#lib/types/theme.ts';
  import {
    createOnboardingConfig,
    createOnboardingFlowState,
    nextStep,
    previousStep
  } from './onboarding-state.svelte';
  import BasicsStep from './steps/BasicsStep.svelte';
  import ImportStep from './steps/ImportStep.svelte';
  import ModelingStep from './steps/ModelingStep.svelte';

  interface Props {
    onComplete: () => void;
  }

  const { onComplete }: Props = $props();

  const steps = [
    { number: 1, title: m.onboarding_step_1_title, hint: m.onboarding_step_1_hint },
    { number: 2, title: m.onboarding_step_2_title, hint: m.onboarding_step_2_hint },
    { number: 3, title: m.onboarding_step_3_title, hint: m.onboarding_step_3_hint }
  ] as const;

  const config = $state(untrack(() => createOnboardingConfig(settingsState.settings)));
  const flow = $state(createOnboardingFlowState());
  const step = $derived(steps[flow.currentStep - 1]);

  let page = $state<HTMLElement>();
  let heading = $state<HTMLElement>();

  /** Reads the new step out from its title, as the button that led to it may be gone */
  async function showStep() {
    await tick();
    page?.scrollTo({ top: 0 });
    heading?.focus({ preventScroll: true });
  }

  async function handleContinue(event: SubmitEvent) {
    event.preventDefault();
    if (flow.isBusy) return;

    flow.isBusy = true;
    flow.errorMessage = null;
    const result = await saveOnboardingSettings($state.snapshot(config));
    flow.isBusy = false;

    if (!result.ok) {
      flow.errorMessage = getToastMessage(result.error);
      return;
    }

    settingsState.settings = result.data;
    nextStep(flow, config);
    await showStep();
  }

  async function handleBack() {
    flow.errorMessage = null;
    previousStep(flow);
    await showStep();
  }

  async function handleLanguageChange(language: Language) {
    config.language = language;
    await applyLanguage(language);
    // The new language redrew the page, dropping the focus
    await tick();
    page?.querySelector<HTMLElement>('input[name="onboarding-language"]:checked')?.focus();
  }

  function handleThemeChange(theme: ThemeValue) {
    config.theme = theme;
    themeState.preview(theme);
  }
</script>

<svelte:head>
  <title>{m.app_name()}</title>
</svelte:head>

<main bind:this={page} class="h-dvh w-full overflow-y-auto bg-background font-sans text-foreground">
  <!-- Messages are not reactive: a new language redraws the page -->
  {#key localeState.activeLocale}
    <div
      class="mx-auto flex min-h-full w-full max-w-3xl flex-col gap-4 p-4 pb-[max(1rem,env(safe-area-inset-bottom))] md:justify-center md:gap-6 md:py-10"
    >
      <header class="flex items-center gap-4">
        <img src="/logo.png" alt="" class="size-14 shrink-0 object-contain md:size-20" />
        <div>
          <h1 class="text-2xl font-bold lg:text-3xl">{m.onboarding_title()}</h1>
          <p class="text-sm text-muted-foreground">{m.onboarding_subtitle()}</p>
        </div>
      </header>

      <div>
        <p class="text-sm text-muted-foreground tabular-nums">
          {m.onboarding_step_progress({ current: flow.currentStep, total: steps.length })}
        </p>
        <div class="mt-2 flex gap-2" aria-hidden="true">
          {#each steps as { number } (number)}
            <div
              class={[
                'h-1 flex-1 rounded-full transition-colors',
                number <= flow.currentStep ? 'bg-primary' : 'bg-muted'
              ]}
            ></div>
          {/each}
        </div>
      </div>

      <section
        aria-labelledby="onboarding-step-title"
        class="rounded-lg border border-border bg-card p-4 md:p-6"
      >
        <h2
          id="onboarding-step-title"
          bind:this={heading}
          tabindex="-1"
          class="text-xl font-semibold outline-none"
        >
          {step.title()}
        </h2>
        <p class="mb-6 text-sm text-muted-foreground">{step.hint()}</p>

        {#if flow.currentStep === 3}
          <ImportStep onBack={() => void handleBack()} {onComplete} />
        {:else}
          <form class="space-y-6" onsubmit={handleContinue}>
            {#if flow.currentStep === 1}
              <BasicsStep
                {config}
                disabled={flow.isBusy}
                onLanguageChange={(language) => void handleLanguageChange(language)}
                onThemeChange={handleThemeChange}
              />
            {:else}
              <ModelingStep {config} disabled={flow.isBusy} />
            {/if}

            {#if flow.errorMessage}
              <p
                class="rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm break-words"
                role="alert"
              >
                {flow.errorMessage}
              </p>
            {/if}

            <div class="flex gap-3 border-t border-border pt-4">
              {#if flow.currentStep > 1}
                <Button variant="ghost" onclick={() => void handleBack()} disabled={flow.isBusy}>
                  {m.onboarding_back()}
                </Button>
              {/if}
              <Button type="submit" class="ml-auto" disabled={flow.isBusy}>
                {m.onboarding_continue()}
              </Button>
            </div>
          </form>
        {/if}
      </section>
    </div>
  {/key}
</main>
