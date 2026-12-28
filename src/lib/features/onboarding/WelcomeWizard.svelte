<script lang="ts">
  /** The first screen of a new installation: preferences, then how the collection begins. */
  import { tick } from 'svelte';
  import type { AppTheme, Language } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type NormalizedError } from '#lib/shared/domain/index.ts';
  import { applyLanguage, localeState } from '#lib/state/locale.svelte.ts';
  import { themeState } from '#lib/state/theme.svelte.ts';
  import { OnboardingState } from './OnboardingState.svelte';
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

  const onboarding = new OnboardingState();
  const step = $derived(steps[onboarding.step - 1]);

  /** Why the choices of this step could not be saved */
  let failure = $state.raw<NormalizedError | null>(null);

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
    if (onboarding.isBusy) return;

    failure = null;
    const result = await onboarding.continue();
    if (result.ok) await showStep();
    else failure = result.error;
  }

  async function handleBack() {
    failure = null;
    onboarding.back();
    await showStep();
  }

  async function handleLanguageChange(language: Language) {
    onboarding.config.language = language;
    await applyLanguage(language);
    // The new language redrew the page, dropping the focus
    await tick();
    page?.querySelector<HTMLElement>('input[name="onboarding-language"]:checked')?.focus();
  }

  function handleThemeChange(theme: AppTheme) {
    onboarding.config.theme = theme;
    themeState.apply(theme);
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
          {m.onboarding_step_progress({ current: onboarding.step, total: steps.length })}
        </p>
        <div class="mt-2 flex gap-2" aria-hidden="true">
          {#each steps as { number } (number)}
            <div
              class={[
                'h-1 flex-1 rounded-full transition-colors',
                number <= onboarding.step ? 'bg-primary' : 'bg-muted'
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

        {#if onboarding.step === 3}
          <ImportStep {onboarding} onBack={() => void handleBack()} {onComplete} />
        {:else}
          <form class="space-y-6" onsubmit={handleContinue}>
            {#if onboarding.step === 1}
              <BasicsStep
                config={onboarding.config}
                disabled={onboarding.isBusy}
                onLanguageChange={(language) => void handleLanguageChange(language)}
                onThemeChange={handleThemeChange}
              />
            {:else}
              <ModelingStep config={onboarding.config} disabled={onboarding.isBusy} />
            {/if}

            {#if failure}
              <p
                class="rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm break-words"
                role="alert"
              >
                {getErrorMessage(failure)}
              </p>
            {/if}

            <div class="flex gap-3 border-t border-border pt-4">
              {#if onboarding.step > 1}
                <Button
                  variant="ghost"
                  onclick={() => void handleBack()}
                  disabled={onboarding.isBusy}
                >
                  {m.onboarding_back()}
                </Button>
              {/if}
              <Button type="submit" class="ml-auto" disabled={onboarding.isBusy}>
                {m.onboarding_continue()}
              </Button>
            </div>
          </form>
        {/if}
      </section>
    </div>
  {/key}
</main>
