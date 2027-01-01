<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import type { Currency, PublicationArgs, PublicationView } from '#lib/bindings.ts';
  import { Button, Textarea } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormPrice,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import FilterChip from '#lib/components/FilterChip.svelte';
  import TextReference from '#lib/components/TextReference.svelte';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    publicationForm,
    publicationSchema,
    toOwnership,
    toPublicationArgs,
    toPurchase,
    type PublicationForm
  } from '../schemas/publication-forms';
  import { getErrorMessage, type NormalizedError } from '#lib/shared/domain/index.ts';
  import { purchaseFailureMessage } from '#lib/services/purchase-errors.ts';
  import { toaster } from '#lib/toaster.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';
  import { currencyOptions } from '#lib/utils/enum-options.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { getPublicationsContext } from '../PublicationsState.svelte';
  import { languageOptions } from '../utils/publications';
  import type { CoverFile } from '../services/PublicationsService';
  import AuthorFields from './AuthorFields.svelte';
  import CoverPicker from './CoverPicker.svelte';
  import OwnershipFields from './OwnershipFields.svelte';
  import PeriodFields from './PeriodFields.svelte';
  import PurchaseFields from './PurchaseFields.svelte';

  interface Props {
    open?: boolean;
    /** The publication to edit; a new one is created when missing */
    item?: PublicationView | null;
    /** What a new publication starts with */
    initial?: Partial<PublicationForm>;
    onSaved?: (id: string) => void;
  }

  let { open = $bindable(false), item = null, initial = {}, onSaved }: Props = $props();

  const formId = $props.id();
  const publication = $derived(item?.publication ?? null);
  const publications = getPublicationsContext();
  const validators = zod(publicationSchema());

  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();
  /** Whether the name of the magazine is typed instead of chosen */
  let isNewSeries = $state(false);
  let cover = $state.raw<CoverFile | null>(null);

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(publicationForm(null), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  const types = [
    { value: 'BOOK', label: m.publications_type_book() },
    { value: 'MAGAZINE', label: m.publications_type_magazine() }
  ] as const;
  const statuses = [
    { value: 'OWNED', label: m.publications_status_owned() },
    { value: 'WANTED', label: m.publications_status_wanted() },
    { value: 'NONE', label: m.publications_status_none() }
  ] as const;

  const languages = $derived(languageOptions(regionalManager.locale));
  const seriesOptions = $derived(
    publications.series.map(({ name }) => ({ value: name, label: name }))
  );
  const typesSeries = $derived(isNewSeries || seriesOptions.length === 0);

  $effect(() => {
    if (!open) return;
    error = null;
    isNewSeries = false;
    cover = null;
    reset({
      data: publicationForm(item, { language: localeState.activeLocale, ...initial })
    });
  });

  /** The description in another language, when there is none in the one in use */
  const reference = $derived.by(() => {
    const description = item?.description;
    return description && description.lang !== localeState.activeLocale
      ? { lang: description.lang, text: description.value }
      : null;
  });

  const findSeries = (name: string) =>
    publications.series.find((one) => one.name.toLowerCase() === name.trim().toLowerCase());

  function chooseSeries(isNew: boolean) {
    isNewSeries = isNew;
    setSeriesName('');
  }

  /** Brings along the publisher of a magazine that is already there, also when it is typed */
  function setSeriesName(name: string) {
    const previous = findSeries($form.seriesName);
    const next = findSeries(name);
    $form.seriesName = name;
    if (next) {
      if (next.id !== previous?.id) $form.seriesPublisher = next.publisher ?? '';
    } else if (previous && $form.seriesPublisher === (previous.publisher ?? '')) {
      $form.seriesPublisher = '';
    }
  }

  function failureMessage(failure: NormalizedError): string {
    if (failure.kind === 'conflict') {
      return $form.type === 'BOOK'
        ? m.publications_error_duplicate_isbn()
        : m.publications_error_duplicate_issue();
    }
    return purchaseFailureMessage(
      failure,
      `${m.publications_error_save()}: ${getErrorMessage(failure)}`
    );
  }

  async function update(id: string, args: PublicationArgs) {
    const result = await publications.update(id, args);
    return result.ok ? { ok: true as const, data: { id, isComplete: true } } : result;
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSaving) return;
    isSaving = true;
    error = null;
    try {
      const result = await validateForm({ update: true });
      if (!result.valid) {
        void focusFirstError(formElement);
        return;
      }
      const args = toPublicationArgs(result.data);
      const saved = publication
        ? await update(publication.id, args)
        : await publications.create(
            {
              publication: args,
              ownership: toOwnership(result.data),
              purchase: toPurchase(result.data)
            },
            cover
          );
      if (!saved.ok) {
        error = failureMessage(saved.error);
        return;
      }
      if (!saved.data.isComplete) toaster.error({ title: m.publications_error_cover() });
      open = false;
      onSaved?.(saved.data.id);
    } finally {
      isSaving = false;
    }
  }
</script>

<DrawerShell
  {open}
  onClose={() => !isSaving && (open = false)}
  size="xl"
  hasChanges={isTainted($tainted) || cover !== null}
  labelledby="publication-form-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="publication-form-title"
      title={publication ? m.publications_edit() : m.publications_add()}
      icon={BookOpen}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  <form bind:this={formElement} class="space-y-6" novalidate onsubmit={handleSubmit}>
    <!-- Lets Enter submit the form, as the footer is outside of it -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>

    {#if !publication}
      <div class="flex flex-wrap gap-2" role="group" aria-label={m.publications_type()}>
        {#each types as { value, label } (value)}
          <FilterChip
            option={{
              label,
              selected: $form.type === value,
              onSelect: () => ($form.type = value)
            }}
          />
        {/each}
      </div>
      <!-- The cover of an existing publication is changed in its details -->
      <CoverPicker bind:cover />
    {/if}

    {#if $form.type === 'BOOK'}
      <FormInput
        id="publication-title"
        label={m.publications_title()}
        bind:value={$form.title}
        error={$errors.title?.[0]}
        disabled={isSaving}
        required
      />
      <AuthorFields
        bind:authors={$form.authors}
        error={$errors.authors?._errors?.[0]}
        disabled={isSaving}
      />
      <div class="grid gap-4 sm:grid-cols-2">
        <FormInput
          id="publication-publisher"
          label={m.publications_publisher()}
          bind:value={$form.publisher}
          error={$errors.publisher?.[0]}
          disabled={isSaving}
          required
        />
        <FormInput
          id="publication-edition"
          label={m.publications_edition()}
          bind:value={$form.edition}
          disabled={isSaving}
        />
        <FormInput
          id="publication-book-year"
          type="number"
          min="1800"
          max="9999"
          label={m.publications_publication_year()}
          bind:value={$form.publicationYear}
          error={$errors.publicationYear?.[0]}
          disabled={isSaving}
        />
        <div>
          <FormInput
            id="publication-isbn"
            label={m.publications_isbn()}
            bind:value={$form.isbn}
            error={$errors.isbn?.[0]}
            aria-describedby="publication-isbn-hint"
            disabled={isSaving}
          />
          {#if !$errors.isbn}
            <p id="publication-isbn-hint" class="mt-1 text-xs text-muted-foreground">
              {m.publications_isbn_hint()}
            </p>
          {/if}
        </div>
      </div>
    {:else}
      <div class="grid gap-4 sm:grid-cols-2">
        {#if typesSeries}
          <div>
            <FormInput
              id="publication-series-name"
              label={m.publications_magazine()}
              bind:value={() => $form.seriesName, (name) => setSeriesName(String(name ?? ''))}
              error={$errors.seriesName?.[0]}
              disabled={isSaving}
              required
            />
            {#if seriesOptions.length > 0}
              <Button
                variant="link"
                class="h-11 px-0 md:h-9"
                disabled={isSaving}
                onclick={() => chooseSeries(false)}
              >
                {m.publications_magazine_existing()}
              </Button>
            {/if}
          </div>
        {:else}
          <FormSelect
            id="publication-series"
            label={m.publications_magazine()}
            options={seriesOptions}
            bind:value={() => $form.seriesName, (name) => setSeriesName(name ?? '')}
            placeholder={m.publications_magazine_placeholder()}
            error={$errors.seriesName?.[0]}
            disabled={isSaving}
            isSearchable
            required
            onQuickAdd={() => chooseSeries(true)}
            quickAddLabel={m.publications_magazine_new()}
          />
        {/if}
        <FormInput
          id="publication-number"
          label={m.publications_number()}
          bind:value={$form.number}
          error={$errors.number?.[0]}
          disabled={isSaving}
          required
        />
        <div>
          <FormInput
            id="publication-series-publisher"
            label={m.publications_publisher()}
            bind:value={$form.seriesPublisher}
            aria-describedby="publication-series-publisher-hint"
            disabled={isSaving}
          />
          <p id="publication-series-publisher-hint" class="mt-1 text-xs text-muted-foreground">
            {m.publications_series_publisher_hint()}
          </p>
        </div>
      </div>
      <PeriodFields
        bind:kind={$form.periodKind}
        bind:year={$form.year}
        bind:month={$form.month}
        bind:endMonth={$form.endMonth}
        bind:quarter={$form.quarter}
        errors={$errors}
        disabled={isSaving}
      />
    {/if}

    <div class="grid gap-4 sm:grid-cols-2">
      <FormSelect
        id="publication-language"
        label={m.publications_language()}
        options={languages}
        bind:value={$form.language}
        placeholder={m.publications_language_placeholder()}
        error={$errors.language?.[0]}
        disabled={isSaving}
        isSearchable
        required
      />
      <FormInput
        id="publication-pages"
        type="number"
        min="1"
        label={m.publications_pages()}
        bind:value={$form.pages}
        error={$errors.pages?.[0]}
        disabled={isSaving}
      />
      <div>
        <FormPrice
          id="publication-cover-price"
          label={m.publications_cover_price()}
          bind:value={$form.coverPrice}
          symbol={regionalManager.getCurrencySymbol($form.coverCurrency)}
          placeholder={m.placeholder_amount()}
          error={$errors.coverPrice?.[0]}
          disabled={isSaving}
        />
        {#if !$errors.coverPrice}
          <p class="mt-1 text-xs text-muted-foreground">{m.publications_cover_price_hint()}</p>
        {/if}
      </div>
      <FormSelect
        id="publication-cover-currency"
        label={m.publications_cover_price_currency()}
        options={currencyOptions()}
        bind:value={() => $form.coverCurrency, (value) => ($form.coverCurrency = value as Currency)}
        disabled={isSaving}
      />
    </div>

    <div class="space-y-2">
      <label
        for="publication-description"
        class="text-[10px] font-bold text-muted-foreground uppercase"
      >
        {m.publications_description()}
      </label>
      <Textarea
        id="publication-description"
        class="min-h-28 rounded-sm bg-background"
        bind:value={() => $form.description, (value) => ($form.description = value ?? '')}
        disabled={isSaving}
      />
      {#if reference}<TextReference {reference} />{/if}
    </div>

    <!-- The status of an existing publication is changed in its details -->
    {#if !publication}
      <div class="space-y-4 border-t border-border pt-6">
        <div class="flex flex-wrap gap-2" role="group" aria-label={m.publications_status()}>
          {#each statuses as { value, label } (value)}
            <FilterChip
              option={{
                label,
                selected: $form.status === value,
                onSelect: () => ($form.status = value)
              }}
            />
          {/each}
        </div>
        {#if $form.status !== 'NONE'}
          <OwnershipFields
            status={$form.status}
            bind:acquiredAt={$form.acquiredAt}
            bind:notes={$form.notes}
            acquiredError={$errors.acquiredAt?.[0]}
            disabled={isSaving}
          />
        {/if}
        {#if $form.status === 'OWNED'}
          <section class="space-y-4" aria-labelledby="publication-purchase-title">
            <div>
              <h3 id="publication-purchase-title" class="text-sm text-muted-foreground">
                {m.publications_purchase()}
              </h3>
              <p class="text-xs text-muted-foreground">{m.publications_purchase_hint()}</p>
            </div>
            <PurchaseFields
              bind:price={$form.price}
              bind:currency={$form.currency}
              bind:sellerId={$form.sellerId}
              priceError={$errors.price?.[0]}
              disabled={isSaving}
              onSellersFailed={() => (error = m.scenery_error_load_form())}
            />
          </section>
        {/if}
      </div>
    {/if}
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.common_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSaving}
    />
  {/snippet}
</DrawerShell>
