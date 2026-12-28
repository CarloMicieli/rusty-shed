<script lang="ts">
  import type { LocalizedText_Serialize } from '#lib/bindings.ts';
  import { DrawerInput } from '#lib/components/drawer/index.ts';
  import { Textarea } from '#lib/components/index.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';
  import { LANGUAGES, languageName } from '#lib/utils/localized-text.ts';

  interface Props {
    id: string;
    label: string;
    /** The text in every language */
    value: LocalizedText_Serialize;
    multiline?: boolean;
    required?: boolean;
    error?: string;
    disabled?: boolean;
  }

  let {
    id,
    label,
    value = $bindable(),
    multiline = false,
    required = false,
    error,
    disabled = false
  }: Props = $props();

  // The language in use comes first, as it is the one most likely to be filled in
  const languages = $derived([
    localeState.activeLocale,
    ...LANGUAGES.filter((language) => language !== localeState.activeLocale)
  ]);
</script>

<fieldset class="space-y-2" aria-describedby={error ? `${id}-error` : undefined}>
  <legend class="text-[10px] font-bold text-muted-foreground uppercase">
    {label}{required ? ' *' : ''}
  </legend>
  {#each languages as language (language)}
    <div class={['grid grid-cols-[5.5rem_1fr] gap-3', multiline ? 'items-start' : 'items-center']}>
      <label for="{id}-{language}" class="text-sm text-muted-foreground">
        <span class="sr-only">{label}:</span>
        {languageName(language)}
      </label>
      {#if multiline}
        <Textarea
          id="{id}-{language}"
          rows={2}
          bind:value={value[language]}
          aria-invalid={error ? 'true' : undefined}
          {disabled}
        />
      {:else}
        <DrawerInput
          id="{id}-{language}"
          bind:value={value[language]}
          aria-invalid={error ? 'true' : undefined}
          {disabled}
        />
      {/if}
    </div>
  {/each}
  {#if error}
    <p id="{id}-error" class="text-xs text-destructive">{error}</p>
  {/if}
</fieldset>
