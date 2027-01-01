<script lang="ts">
  /**
   * Looks for the model of a form among those that are stored, as soon as its manufacturer and its
   * product code are known, and tells how many of them the user has.
   */
  import { untrack, type Snippet } from 'svelte';
  import PackageCheck from '@lucide/svelte/icons/package-check';
  import { resolve } from '$app/paths';
  import * as m from '#lib/paraglide/messages.js';
  import {
    catalogueExtrasFor,
    type CatalogueExtras,
    type CatalogueModel
  } from '#lib/utils/catalogue-extras.ts';
  import {
    storedModelDetails,
    toStoredCatalogue,
    type StoredModelDetails
  } from '../utils/storedModel';
  import { StoredModelFinder } from './CollectionFormStates.svelte';

  interface Props {
    manufacturerId: string | null;
    productCode: string;
    /** What the form knows of its model, which no longer counts once the model is another */
    catalogue: CatalogueExtras | null;
    /** Fills in the form */
    onFound: (details: StoredModelDetails, catalogue: CatalogueModel) => void;
    /** The form is about another model now: it gets back what it had */
    onForgotten: () => void;
    /** Shown for a model that isn't stored */
    children?: Snippet;
  }

  const { manufacturerId, productCode, catalogue, onFound, onForgotten, children }: Props =
    $props();

  /** Long enough to type the next character of the code */
  const DELAY = 300;

  const finder = new StoredModelFinder();
  const code = $derived(productCode.trim());
  const stored = $derived(
    catalogueExtrasFor({ manufacturerId, productCode, catalogue })?.stored ?? null
  );
  const owned = $derived(stored?.copies.filter(({ isPreorder }) => !isPreorder) ?? []);
  const preordered = $derived(stored?.copies.filter(({ isPreorder }) => isPreorder) ?? []);
  const shownCopy = $derived(owned.at(0) ?? preordered.at(0));

  $effect(() => {
    if (catalogue?.stored && !stored) untrack(onForgotten);
  });

  $effect(() => {
    const args = manufacturerId && code ? { manufacturerId, productCode: code } : null;
    // A form that is shown again knows its model already
    if (!args || untrack(() => stored)) return;
    const timer = setTimeout(async () => {
      const found = await finder.find(args);
      if (found) onFound(storedModelDetails(found), toStoredCatalogue(args, found));
    }, DELAY);
    return () => {
      clearTimeout(timer);
      finder.cancel();
    };
  });
</script>

<div aria-live="polite">
  {#if stored}
    <div
      class="flex items-start gap-2 rounded-sm border border-primary/50 bg-primary/10 px-3 py-2 text-sm"
    >
      <PackageCheck size={16} class="mt-0.5 shrink-0 text-primary" aria-hidden="true" />
      <div class="min-w-0 space-y-1">
        <p class="font-medium">
          {#if owned.length > 0}{m.stored_model_owned({ count: owned.length })}{/if}
          {#if preordered.length > 0}
            {m.stored_model_preordered({ count: preordered.length })}
          {/if}
          {#if !shownCopy}{m.stored_model_known()}{/if}
          {#if shownCopy}
            <a
              href={resolve('/collection/[itemId]', {
                itemId: shownCopy.collectionItemId.split(':').at(-1) ?? ''
              })}
              class="underline underline-offset-4 hover:text-primary"
            >
              {m.stored_model_show()}
            </a>
          {/if}
        </p>
        <p class="text-xs text-muted-foreground">
          {m.stored_model_details()}
          {#if stored.vehicleCount > 0}
            {m.catalogue_lookup_vehicles({ count: stored.vehicleCount })}
          {/if}
        </p>
      </div>
    </div>
  {/if}
</div>
{#if !stored}
  {@render children?.()}
{/if}
