<script lang="ts">
  import Container from '@lucide/svelte/icons/container';
  import Plus from '@lucide/svelte/icons/plus';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { ContainerSize, FormationElementView, SetWagonLoadsArgs } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { Button } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { prototypeName } from '#lib/utils/prototypes.ts';
  import { CONTAINER_SIZES, sizeLabel } from '../utils/wagon-loads';

  interface Props {
    /** The place of the wagon in the train */
    element: FormationElementView;
    /** The drawer stays open, with the reason, when it wasn't saved */
    onSave: (args: SetWagonLoadsArgs) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { element, onSave, onClose }: Props = $props();

  // The limits of the backend
  const MAX_LOADS = 20;
  const MAX_QUANTITY = 99;
  const MAX_LIVERY_LENGTH = 100;

  interface LoadForm {
    uid: string;
    size: ContainerSize;
    livery: string;
    quantity: number | string | null;
  }

  let isSubmitting = $state(false);
  let error = $state<string | null>(null);

  const isQuantity = (value: LoadForm['quantity']) =>
    value !== '' &&
    Number.isInteger(Number(value)) &&
    Number(value) >= 1 &&
    Number(value) <= MAX_QUANTITY;

  const form = createDrawerForm({
    initial: () => ({
      loads: element.loads.map(({ size, livery, quantity }): LoadForm => ({
        uid: crypto.randomUUID(),
        size,
        livery: livery ?? '',
        quantity
      }))
    }),
    // The error of the quantity, by load
    validate: ({ loads }): Record<string, string> =>
      Object.fromEntries(
        loads
          .filter(({ quantity }) => !isQuantity(quantity))
          .map(({ uid }) => [uid, m.formations_load_quantity_error({ max: MAX_QUANTITY })])
      )
  });

  const sizeOptions = CONTAINER_SIZES.map((size) => ({ value: size, label: sizeLabel(size) }));

  function add() {
    form.values.loads.push({
      uid: crypto.randomUUID(),
      size: 'FEET20',
      livery: '',
      quantity: 1
    });
  }

  async function handleSubmit() {
    if (isSubmitting) return;
    form.touch();
    if (!form.isValid) return;
    isSubmitting = true;
    error = null;
    const result = await onSave({
      loads: form.values.loads.map(({ size, livery, quantity }) => ({
        size,
        livery: livery.trim() || null,
        quantity: Number(quantity)
      }))
    });
    isSubmitting = false;
    if (result.ok) onClose();
    else error = getErrorMessage(result.error);
  }
</script>

<DrawerShell
  open
  {onClose}
  {error}
  size="md"
  hasChanges={form.isDirty}
  labelledby="wagon-loads-title"
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="wagon-loads-title"
      title={m.formations_loads_title()}
      subtitle={`${prototypeName(element.prototype)} · ${element.prototype.railwayCompanyName}`}
      icon={Container}
      onClose={requestClose}
    />
  {/snippet}

  <form
    class="space-y-4"
    novalidate
    onsubmit={(event) => {
      event.preventDefault();
      void handleSubmit();
    }}
  >
    <!-- Lets Enter submit the form; the visible button is in the footer -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>

    <p class="text-sm text-muted-foreground">
      {form.values.loads.length > 0 ? m.formations_loads_hint() : m.formations_loads_none()}
    </p>
    <ol class="space-y-4">
      {#each form.values.loads as load, index (load.uid)}
        <li class="space-y-3 rounded-sm border border-border p-3">
          <div class="flex items-start gap-3">
            <div class="min-w-0 flex-1">
              <FormSelect
                id={`load-size-${load.uid}`}
                label={m.formations_load_size()}
                options={sizeOptions}
                bind:value={load.size}
              />
            </div>
            <div class="w-24 shrink-0">
              <FormInput
                id={`load-quantity-${load.uid}`}
                label={m.formations_load_quantity()}
                type="number"
                min={1}
                max={MAX_QUANTITY}
                error={form.errors[load.uid]}
                bind:value={load.quantity}
              />
            </div>
            <Button
              type="button"
              variant="ghost"
              size="icon"
              class="mt-4 size-11 shrink-0"
              aria-label={m.formations_loads_remove({ number: index + 1 })}
              onclick={() => form.values.loads.splice(index, 1)}
            >
              <Trash2 size={18} aria-hidden="true" />
            </Button>
          </div>
          <FormInput
            id={`load-livery-${load.uid}`}
            label={m.rolling_stock_field_livery()}
            placeholder={m.formations_load_livery_placeholder()}
            maxLength={MAX_LIVERY_LENGTH}
            bind:value={load.livery}
          />
        </li>
      {/each}
    </ol>
    <Button
      type="button"
      variant="outline"
      class="h-11 w-full border-dashed"
      disabled={form.values.loads.length >= MAX_LOADS}
      onclick={add}
    >
      <Plus size={16} aria-hidden="true" />
      {m.formations_loads_add()}
    </Button>
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.common_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSubmitting}
    />
  {/snippet}
</DrawerShell>
