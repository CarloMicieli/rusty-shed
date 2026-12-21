<script lang="ts">
  import type { Language } from '$lib/bindings';
  import { Textarea } from '$lib/components';
  import { FormInput } from '$lib/components/drawer';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '$lib/components/ui/tabs';
  import * as m from '$lib/paraglide/messages.js';
  import { SCENERY_LANGUAGES } from '$lib/schemas/scenery-forms';
  import type { SceneryProductForm } from '$lib/schemas/scenery-forms';

  interface Props {
    texts: SceneryProductForm['translations'];
    /** The message for each language whose description is missing */
    errors: Partial<Record<Language, string>>;
    language: Language;
    disabled?: boolean;
  }

  let { texts = $bindable(), errors, language = $bindable(), disabled = false }: Props = $props();

  /** Replaces the texts as a whole: the form does not notice changes made inside of them */
  function setText(
    lang: Language,
    field: 'description' | 'details',
    value: string | number | null | undefined
  ) {
    texts = { ...texts, [lang]: { ...texts[lang], [field]: String(value ?? '') } };
  }

  const labels: Record<Language, string> = {
    en: m.settings_language_option_english(),
    it: m.settings_language_option_italian(),
    de: m.settings_language_option_german(),
    fr: m.settings_language_option_french()
  };
</script>

<section class="space-y-3">
  <div>
    <h3 class="font-medium">{m.scenery_texts()}</h3>
    <p class="text-sm text-muted-foreground">{m.scenery_texts_hint()}</p>
  </div>
  <Tabs bind:value={() => language, (next) => (language = next as Language)} class="gap-4">
    <TabsList class="h-auto w-full p-1">
      {#each SCENERY_LANGUAGES as lang (lang)}
        <TabsTrigger
          value={lang}
          aria-label={labels[lang]}
          class={['h-10 cursor-pointer md:h-8', errors[lang] && 'text-destructive!']}
        >
          <span class="sm:hidden">{lang.toUpperCase()}</span>
          <span class="hidden sm:inline">{labels[lang]}</span>
          {#if texts[lang].description.trim()}
            <span class="size-1.5 rounded-full bg-primary" aria-hidden="true"></span>
          {/if}
        </TabsTrigger>
      {/each}
    </TabsList>
    {#each SCENERY_LANGUAGES as lang (lang)}
      <TabsContent value={lang} class="space-y-4">
        <FormInput
          id={`scenery-description-${lang}`}
          label={m.scenery_description()}
          bind:value={() => texts[lang].description, (value) => setText(lang, 'description', value)}
          error={errors[lang]}
          {disabled}
        />
        <div class="space-y-1">
          <label
            for={`scenery-details-${lang}`}
            class="text-[10px] font-bold text-muted-foreground uppercase"
          >
            {m.scenery_more_details()}
          </label>
          <Textarea
            id={`scenery-details-${lang}`}
            class="min-h-28 rounded-sm bg-background"
            bind:value={() => texts[lang].details, (value) => setText(lang, 'details', value)}
            {disabled}
          />
        </div>
      </TabsContent>
    {/each}
  </Tabs>
</section>
