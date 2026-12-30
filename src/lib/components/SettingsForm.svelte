<script lang="ts">
  import { fromAction } from 'svelte/attachments';
  import { tick, untrack, type Snippet } from 'svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import { settingsSchema } from '#lib/schemas/settings.ts';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import { log } from '#lib/tauri-logger.ts';
  import { Input } from '#lib/components/ui/input/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as Select from '#lib/components/ui/select/index.ts';
  import { guardNavigation } from '#lib/navigation-guard.ts';
  import { currencyOptions, scaleOptions as getScaleOptions } from '#lib/utils/enum-options.ts';
  import type {
    AppTheme,
    Currency,
    Language,
    MeasureUnit,
    PowerMethod,
    PurchaseCurrencyStatus,
    Scale,
    UpdateSettingsInput_Deserialize,
    UserSettings_Serialize
  } from '#lib/bindings.ts';

  interface Props {
    settings: UserSettings_Serialize;
    saving?: boolean;
    /** How many purchases depend on the currency; unknown until it is loaded */
    currencyStatus?: PurchaseCurrencyStatus | null;
    converting?: boolean;
    onconvert?: () => void;
    /** Saves the settings and tells whether it worked */
    onsubmit: (payload: UpdateSettingsInput_Deserialize) => Promise<boolean>;
  }

  const {
    settings: initialSettings,
    saving = false,
    currencyStatus = null,
    converting = false,
    onconvert,
    onsubmit
  }: Props = $props();

  /** The purchases keep their value in the currency of the settings */
  const isCurrencyLocked = $derived((currencyStatus?.purchaseCount ?? 0) > 0);
  const unconvertedCount = $derived(currencyStatus?.unconvertedCount ?? 0);

  // Capture initial values as snapshot to avoid Svelte 5 reactivity warnings
  const settingsSnapshot = untrack(() => $state.snapshot(initialSettings));

  let formElement: HTMLFormElement | undefined = $state();
  /** Goes on to the page that was requested with unsaved changes, while asking about them */
  let leavePage = $state.raw<(() => void) | null>(null);
  /** The same, once the user chose to save first */
  let leaveOnceSaved: (() => void) | null = null;

  const formObj = superForm(
    {
      currency: settingsSnapshot.currency,
      measureUnit: settingsSnapshot.measureUnit,
      favouriteScale: settingsSnapshot.favouriteScale,
      powerMethod: settingsSnapshot.powerMethod,
      language: settingsSnapshot.language,
      theme: settingsSnapshot.theme,
      catalogueBaseUrl: settingsSnapshot.catalogueBaseUrl,
      developerMode: settingsSnapshot.developerMode
    },
    {
      SPA: true,
      dataType: 'json',
      validators: zod(settingsSchema),
      onUpdate: async ({ form: formData, cancel }) => {
        const leave = leaveOnceSaved;
        leaveOnceSaved = null;
        if (formData.valid) {
          void save(formData.data, leave);
          // The page starts over once saved; until then, or if it fails, keep what was entered
          cancel();
        }
      },
      onError: ({ result }) => {
        log.error(`[Settings] Failed to submit the form: ${String(result.error)}`);
      }
    }
  );

  const { form, enhance, tainted, errors, isTainted, reset } = formObj;

  const hasUnsavedChanges = $derived(isTainted($tainted));

  $effect(() =>
    guardNavigation({
      hasChanges: () => hasUnsavedChanges,
      ask: (leave) => (leavePage = leave)
    })
  );

  async function save(payload: UpdateSettingsInput_Deserialize, leave: (() => void) | null) {
    if (await onsubmit(payload)) leave?.();
  }

  /** Submits the form as its button does, so that a wrong value is shown instead of leaving */
  function saveAndLeave() {
    leaveOnceSaved = leavePage;
    leavePage = null;
    formElement?.requestSubmit();
  }

  function discardAndLeave() {
    const leave = leavePage;
    leavePage = null;
    reset();
    // Once the changes are gone, nothing holds the navigation any more
    if (leave) void tick().then(leave);
  }

  const lengthUnitOptions: { label: string; value: MeasureUnit }[] = [
    { label: m.settings_unit_metric(), value: 'Metric' },
    { label: m.settings_unit_imperial(), value: 'Imperial' }
  ];

  const powerMethodOptions: { label: string; value: PowerMethod; helper?: string }[] = [
    { label: m.settings_power_ac(), value: 'AC', helper: m.settings_power_ac_helper() },
    { label: m.settings_power_dc(), value: 'DC', helper: m.settings_power_dc_helper() },
    {
      label: m.settings_power_trix(),
      value: 'TRIX_EXPRESS',
      helper: m.settings_power_trix_helper()
    }
  ];

  const scaleOptions = getScaleOptions();

  const themeOptions: { label: string; value: AppTheme }[] = [
    { label: m.settings_theme_system(), value: 'system' },
    { label: m.settings_theme_light(), value: 'steampunk-light' },
    { label: m.settings_theme_dark(), value: 'steampunk-dark' }
  ];

  // Each language in its own words, to be found whatever the current one is
  const languageOptions: { label: string; value: Language }[] = [
    { label: 'English', value: 'en' },
    { label: 'Italiano', value: 'it' },
    { label: 'Deutsch', value: 'de' },
    { label: 'Français', value: 'fr' }
  ];
</script>

{#snippet Field(
  id: string,
  label: string,
  value: string,
  options: { label: string; value: string }[],
  error: string[] | undefined,
  onChange: (value: string) => void,
  disabled: boolean = false,
  description?: Snippet
)}
  <div class="grid gap-2 py-4 sm:grid-cols-2 sm:items-center sm:gap-6">
    <label class="text-sm font-medium" for={id}>{label}</label>
    <div>
      <Select.Root type="single" {value} {disabled} onValueChange={onChange}>
        <Select.Trigger
          {id}
          class="w-full data-[size=default]:h-11 md:data-[size=default]:h-9"
          aria-invalid={!!error}
          aria-describedby={description ? `${id}-description` : undefined}
        >
          {options.find((option) => option.value === value)?.label ?? ''}
        </Select.Trigger>
        <Select.Content>
          {#each options as option (option.value)}
            <Select.Item value={option.value} label={option.label} />
          {/each}
        </Select.Content>
      </Select.Root>
      {#if error}<p class="mt-1 text-xs text-destructive">{error}</p>{/if}
      {#if description}
        <div id={`${id}-description`} class="mt-2 text-xs text-muted-foreground">
          {@render description()}
        </div>
      {/if}
    </div>
  </div>
{/snippet}

{#snippet currencyLock()}
  <p>{m.settings_currency_locked({ currency: initialSettings.currency })}</p>
  {#if unconvertedCount > 0}
    <p class="mt-2">{m.settings_currency_unconverted({ count: unconvertedCount })}</p>
    <Button
      type="button"
      variant="outline"
      class="mt-2 h-11 md:h-9"
      disabled={converting}
      onclick={onconvert}
    >
      {converting
        ? m.settings_currency_converting()
        : m.settings_currency_convert({ currency: initialSettings.currency })}
    </Button>
  {/if}
{/snippet}

<form
  bind:this={formElement}
  class="max-w-4xl space-y-4"
  method="POST"
  {@attach fromAction(enhance)}
>
  <section
    aria-labelledby="settings-profile"
    class="rounded-lg border border-border bg-card p-4 md:p-6"
  >
    <h2 id="settings-profile" class="text-xl font-semibold">{m.settings_title()}</h2>
    <p class="text-sm text-muted-foreground">{m.settings_subtitle()}</p>

    <div class="mt-2 -mb-4 divide-y divide-border">
      {@render Field(
        'language',
        m.settings_language_label(),
        $form.language,
        languageOptions,
        $errors.language,
        (value) => ($form.language = value as Language)
      )}
      {@render Field(
        'currency',
        m.currency_label(),
        $form.currency,
        currencyOptions(),
        $errors.currency,
        (value) => ($form.currency = value as Currency),
        isCurrencyLocked,
        isCurrencyLocked ? currencyLock : undefined
      )}
      {@render Field(
        'length-unit',
        m.settings_unit_label(),
        $form.measureUnit,
        lengthUnitOptions,
        $errors.measureUnit,
        (value) => ($form.measureUnit = value as MeasureUnit)
      )}
      {@render Field(
        'theme',
        m.settings_theme_label(),
        $form.theme,
        themeOptions,
        $errors.theme,
        (value) => ($form.theme = value as AppTheme)
      )}
    </div>
  </section>

  <section
    aria-labelledby="settings-modeling"
    class="rounded-lg border border-border bg-card p-4 md:p-6"
  >
    <h2 id="settings-modeling" class="text-xl font-semibold">{m.settings_modeling_title()}</h2>
    <p class="text-sm text-muted-foreground">{m.settings_modeling_subtitle()}</p>

    <div class="mt-2 divide-y divide-border">
      {@render Field(
        'scale',
        m.settings_scale_label(),
        $form.favouriteScale,
        scaleOptions,
        $errors.favouriteScale,
        (value) => ($form.favouriteScale = value as Scale)
      )}

      <fieldset class="pt-4">
        <legend class="float-left mb-3 w-full text-sm font-medium">
          {m.settings_power_label()}
        </legend>
        <div class="clear-both grid gap-3 md:grid-cols-3">
          {#each powerMethodOptions as option (option.value)}
            <label
              class={[
                'flex cursor-pointer gap-3 rounded-lg border p-3 transition-colors has-focus-visible:ring-2 has-focus-visible:ring-ring',
                $form.powerMethod === option.value
                  ? 'border-primary bg-primary/15'
                  : 'border-border hover:border-primary/50'
              ]}
            >
              <input
                class="mt-0.5 size-4 shrink-0 accent-primary outline-none"
                type="radio"
                name="power-method"
                value={option.value}
                bind:group={$form.powerMethod}
              />
              <span>
                <span class="block text-sm font-medium">{option.label}</span>
                {#if option.helper}
                  <span class="block text-xs text-muted-foreground">{option.helper}</span>
                {/if}
              </span>
            </label>
          {/each}
        </div>
        {#if $errors.powerMethod}
          <p class="mt-1 text-xs text-destructive">{$errors.powerMethod}</p>
        {/if}
      </fieldset>
    </div>
  </section>

  <section
    aria-labelledby="settings-catalogue"
    class="rounded-lg border border-border bg-card p-4 md:p-6"
  >
    <h2 id="settings-catalogue" class="text-xl font-semibold">{m.settings_catalogue_title()}</h2>
    <p class="text-sm text-muted-foreground">{m.settings_catalogue_subtitle()}</p>

    <div class="mt-4 space-y-2">
      <label class="text-sm font-medium" for="catalogue-url">
        {m.settings_catalogue_url_label()}
      </label>
      <div class="flex flex-col gap-2 sm:flex-row">
        <Input
          id="catalogue-url"
          type="text"
          inputmode="url"
          autocomplete="off"
          class="h-11 md:h-9"
          bind:value={$form.catalogueBaseUrl}
          aria-invalid={!!$errors.catalogueBaseUrl}
          aria-describedby={$errors.catalogueBaseUrl ? 'catalogue-url-error' : undefined}
        />
        <Button
          type="button"
          variant="outline"
          class="h-11 md:h-9"
          disabled={$form.catalogueBaseUrl === settingsState.defaultCatalogueBaseUrl}
          onclick={() => ($form.catalogueBaseUrl = settingsState.defaultCatalogueBaseUrl)}
        >
          {m.settings_catalogue_restore()}
        </Button>
      </div>
      {#if $errors.catalogueBaseUrl}
        <p id="catalogue-url-error" class="text-xs text-destructive">{$errors.catalogueBaseUrl}</p>
      {/if}
    </div>
  </section>

  <section
    aria-labelledby="settings-advanced"
    class="rounded-lg border border-border bg-card p-4 md:p-6"
  >
    <h2 id="settings-advanced" class="text-xl font-semibold">{m.settings_advanced_title()}</h2>

    <label
      class={[
        'mt-4 flex cursor-pointer gap-3 rounded-lg border p-3 transition-colors has-focus-visible:ring-2 has-focus-visible:ring-ring',
        $form.developerMode
          ? 'border-primary bg-primary/15'
          : 'border-border hover:border-primary/50'
      ]}
    >
      <input
        class="mt-0.5 size-4 shrink-0 accent-primary outline-none"
        type="checkbox"
        aria-labelledby="developer-mode-label"
        aria-describedby="developer-mode-hint"
        bind:checked={$form.developerMode}
      />
      <span>
        <span id="developer-mode-label" class="block text-sm font-medium">
          {m.settings_developer_mode_label()}
        </span>
        <span id="developer-mode-hint" class="block text-xs text-muted-foreground">
          {m.settings_developer_mode_hint()}
        </span>
      </span>
    </label>
  </section>

  <!-- With changes it stays in view; the padding of the page keeps it above the bottom navigation -->
  <div
    class={[
      'flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-end sm:gap-4',
      hasUnsavedChanges &&
        'sticky bottom-0 z-10 rounded-lg border border-border bg-card p-3 shadow-lg'
    ]}
  >
    {#if hasUnsavedChanges}
      <p class="text-sm text-muted-foreground" role="status">{m.settings_unsaved_changes()}</p>
    {/if}
    <Button variant="rusty" type="submit" disabled={saving}>
      {saving ? m.settings_saving_button() : m.save_button()}
    </Button>
  </div>
</form>

{#if leavePage}
  <AlertDialog.Root open onOpenChange={(open) => !open && (leavePage = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.settings_leave_title()}</AlertDialog.Title>
        <AlertDialog.Description>{m.settings_leave_description()}</AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.drawer_discard_cancel()}</AlertDialog.Cancel>
        <Button type="button" variant="outline" onclick={discardAndLeave}>
          {m.drawer_discard_confirm()}
        </Button>
        <AlertDialog.Action disabled={saving} onclick={saveAndLeave}>
          {m.save_button()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
