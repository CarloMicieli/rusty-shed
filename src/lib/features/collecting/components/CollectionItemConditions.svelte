<script lang="ts">
  import InPlaceSelectEdit from '#lib/components/InPlaceSelectEdit.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { getCollectionContext } from '../CollectionState.svelte';
  import type {
    CollectionItemView,
    CollectionItemUpdateArgs,
    ModelCondition,
    BoxCondition,
    PurchaseCondition
  } from '#lib/bindings.ts';

  const collectionState = getCollectionContext();

  interface Props {
    item: CollectionItemView;
    onItemUpdated?: () => Promise<void>;
  }

  let { item, onItemUpdated }: Props = $props();

  function modelConditionLabel(c: ModelCondition): string {
    switch (c) {
      case 'MINT':
        return m.collection_item_condition_mint();
      case 'NEAR_MINT':
        return m.collection_item_condition_near_mint();
      case 'EXCELLENT':
        return m.collection_item_condition_excellent();
      case 'VERY_GOOD':
        return m.collection_item_condition_very_good();
      case 'GOOD':
        return m.collection_item_condition_good();
      case 'FAIR':
        return m.collection_item_condition_fair();
      case 'POOR':
        return m.collection_item_condition_poor();
      case 'FOR_PARTS':
        return m.collection_item_condition_for_parts();
    }
  }

  function boxConditionLabel(c: BoxCondition): string {
    switch (c) {
      case 'ORIGINAL_MINT':
        return m.collection_item_box_original_mint();
      case 'ORIGINAL_GOOD':
        return m.collection_item_box_original_good();
      case 'ORIGINAL_WORN':
        return m.collection_item_box_original_worn();
      case 'REPLACEMENT_BOX':
        return m.collection_item_box_replacement();
      case 'NO_BOX':
        return m.collection_item_box_no_box();
    }
  }

  function purchaseConditionLabel(c: PurchaseCondition): string {
    switch (c) {
      case 'NEW':
        return m.collection_item_purchase_condition_new();
      case 'PRE_OWNED':
        return m.collection_item_purchase_condition_pre_owned();
    }
  }

  const purchaseConditionOptions: PurchaseCondition[] = ['NEW', 'PRE_OWNED'];
  const modelConditionOptions: ModelCondition[] = [
    'MINT',
    'NEAR_MINT',
    'EXCELLENT',
    'VERY_GOOD',
    'GOOD',
    'FAIR',
    'POOR',
    'FOR_PARTS'
  ];
  const boxConditionOptions: BoxCondition[] = [
    'ORIGINAL_MINT',
    'ORIGINAL_GOOD',
    'ORIGINAL_WORN',
    'REPLACEMENT_BOX',
    'NO_BOX'
  ];

  function isPositiveCondition(value: string): boolean {
    return ['NEW', 'MINT', 'ORIGINAL_MINT'].includes(value);
  }

  async function saveUpdate(update: CollectionItemUpdateArgs): Promise<void> {
    const result = await collectionState.updateItem(item.id, update);
    // Throwing keeps the editor open, with its message
    if (!result.ok) throw new Error(result.error.message);
    await onItemUpdated?.();
  }

  const purchaseConditionSelectOptions = $derived([
    { value: '', label: m.collection_item_not_recorded() },
    ...purchaseConditionOptions.map((o) => ({ value: o, label: purchaseConditionLabel(o) }))
  ]);
  const modelConditionSelectOptions = $derived([
    { value: '', label: m.collection_item_not_recorded() },
    ...modelConditionOptions.map((o) => ({ value: o, label: modelConditionLabel(o) }))
  ]);
  const boxConditionSelectOptions = $derived([
    { value: '', label: m.collection_item_not_recorded() },
    ...boxConditionOptions.map((o) => ({ value: o, label: boxConditionLabel(o) }))
  ]);
</script>

<dl class="divide-y divide-border border-t border-border text-sm">
  <div class="flex items-center justify-between gap-4 py-1.5">
    <dt class="text-muted-foreground">{m.collection_item_purchase_condition()}</dt>
    <dd class="text-right">
      <InPlaceSelectEdit
        value={item.purchaseCondition ?? ''}
        ariaLabel={m.collection_item_purchase_condition()}
        displayLabel={item.purchaseCondition
          ? purchaseConditionLabel(item.purchaseCondition)
          : m.collection_item_not_recorded()}
        options={purchaseConditionSelectOptions}
        placeholder={m.collection_item_not_recorded()}
        class={item.purchaseCondition && isPositiveCondition(item.purchaseCondition)
          ? 'text-primary'
          : ''}
        onSave={(v) =>
          saveUpdate({ kind: 'purchaseCondition', data: { purchase_condition: v || null } })}
      />
    </dd>
  </div>
  <div class="flex items-center justify-between gap-4 py-1.5">
    <dt class="text-muted-foreground">{m.collection_item_model_condition()}</dt>
    <dd class="text-right">
      <InPlaceSelectEdit
        value={item.modelCondition ?? ''}
        ariaLabel={m.collection_item_model_condition()}
        displayLabel={item.modelCondition
          ? modelConditionLabel(item.modelCondition)
          : m.collection_item_not_recorded()}
        options={modelConditionSelectOptions}
        placeholder={m.collection_item_not_recorded()}
        class={item.modelCondition && isPositiveCondition(item.modelCondition)
          ? 'text-primary'
          : ''}
        onSave={(v) => saveUpdate({ kind: 'modelCondition', data: { model_condition: v || null } })}
      />
    </dd>
  </div>
  <div class="flex items-center justify-between gap-4 py-1.5">
    <dt class="text-muted-foreground">{m.collection_item_box_condition()}</dt>
    <dd class="text-right">
      <InPlaceSelectEdit
        value={item.boxCondition ?? ''}
        ariaLabel={m.collection_item_box_condition()}
        displayLabel={item.boxCondition
          ? boxConditionLabel(item.boxCondition)
          : m.collection_item_not_recorded()}
        options={boxConditionSelectOptions}
        placeholder={m.collection_item_not_recorded()}
        class={item.boxCondition && isPositiveCondition(item.boxCondition) ? 'text-primary' : ''}
        onSave={(v) => saveUpdate({ kind: 'boxCondition', data: { box_condition: v || null } })}
      />
    </dd>
  </div>
</dl>
