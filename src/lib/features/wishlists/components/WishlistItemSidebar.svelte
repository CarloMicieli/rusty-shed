<script lang="ts">
  import * as m from '$lib/paraglide/messages.js';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import { Button } from '$lib/components/ui/button';
  import * as Popover from '$lib/components/ui/popover';
  import { Calendar } from '$lib/components/ui/calendar';
  import { commands } from '$lib/bindings';
  import type {
    Currency,
    SellerView,
    WishlistItem,
    WishlistPriority,
    WishlistStatus
  } from '$lib/bindings';
  import { toaster } from '$lib/toaster';
  import { CalendarDate } from '@internationalized/date';
  import { CurrencyInput } from '$lib/components';
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import InPlaceEdit from '$lib/components/InPlaceEdit.svelte';
  import InPlaceSelectEdit from '$lib/components/InPlaceSelectEdit.svelte';
  import { cn } from '$lib/utils.js';
  import { isOpenItem } from '../utils/wishlist-items';
  import TrackedPrices from './TrackedPrices.svelte';

  interface Props {
    item: WishlistItem;
    wishlistId: string;
    wishlistName: string;
    defaultCurrency?: Currency;
    /** Where the names of the sellers of the tracked prices come from */
    sellers?: SellerView[];
    onUpdate?: () => void;
    /** Starts recording the purchase; offered only while the model is still to buy */
    onPurchase?: () => void;
    /** Starts recording the price of a seller; offered only while the model is still to buy */
    onTrackPrice?: () => void;
    class?: string;
  }

  let {
    item = $bindable(),
    wishlistId,
    wishlistName,
    defaultCurrency = 'EUR' as Currency,
    sellers = [],
    onUpdate,
    onPurchase,
    onTrackPrice,
    class: className
  }: Props = $props();

  // ── Active inline-edit field ─────────────────────────────────────────────
  // Used only for desiredPrice and addedDate (text input / calendar).
  // Priority and Status use Select.Root with their own open state.
  type EditableField = 'desiredPrice';
  let activeField = $state<EditableField | null>(null);

  // ── Price edit state ─────────────────────────────────────────────────────
  let priceInputCents = $state<number | null>(null);
  let priceError = $state<string | null>(null);
  let priceDisplayValue = $state<string>('');
  let priceHasInvalidInput = $state<boolean>(false);

  // ── Date popover state ───────────────────────────────────────────────────
  let datePopoverOpen = $state(false);

  // ── Date formatter ──────────────────────────────────────────────────────
  // Delegate to RegionalManager to ensure OS locale (via Tauri) is used.
  const formatDate = (iso: string) => regionalManager.formatDate(iso);

  // ── Price formatter ─────────────────────────────────────────────────────
  const formatPrice = (amount: number, currency: string) =>
    regionalManager.formatCurrencyWith(amount, currency);

  // ── Priority label ───────────────────────────────────────────────────────
  function priorityLabel(p: WishlistPriority): string {
    switch (p) {
      case 'LOW':
        return m.wishlist_priority_low();
      case 'NORMAL':
        return m.wishlist_priority_normal();
      case 'HIGH':
        return m.wishlist_priority_high();
    }
  }

  // ── Status label ─────────────────────────────────────────────────────────
  function statusLabel(s: WishlistStatus): string {
    switch (s) {
      case 'WANTED':
        return m.wishlist_item_status_wanted();
      case 'ON_ORDER':
        return m.wishlist_item_status_on_order();
      case 'PURCHASED':
        return m.wishlist_item_status_purchased();
      case 'IGNORED':
        return m.wishlist_item_status_ignored();
    }
  }

  // ── Activate / deactivate field ──────────────────────────────────────────
  function activateDesiredPrice() {
    activeField = 'desiredPrice';
    priceError = null;
    priceInputCents = item.desiredPrice ? Number(item.desiredPrice.amount) : null;
  }

  function cancelField() {
    activeField = null;
    priceError = null;
    datePopoverOpen = false;
  }

  // ── Generic save helper with optimistic update + rollback ────────────────
  async function saveField(
    partialArgs: Partial<{
      priority: WishlistPriority | null;
      status: WishlistStatus | null;
      desiredPriceAmount: number | null | undefined;
      desiredPriceCurrency: string | null;
      addedDate: string | null;
      notes: string | null;
    }>,
    optimisticUpdate: () => void,
    rollback: () => void
  ): Promise<boolean> {
    optimisticUpdate();
    activeField = null;
    datePopoverOpen = false;

    try {
      const result: unknown = await commands.updateWishlistItem({
        wishlistId,
        itemId: item.id,
        priority: partialArgs.priority ?? null,
        status: partialArgs.status ?? null,
        desiredPriceAmount: partialArgs.desiredPriceAmount,
        desiredPriceCurrency: partialArgs.desiredPriceCurrency ?? null,
        addedDate: partialArgs.addedDate ?? null,
        // Left out unless given, as null clears the notes
        notes: partialArgs.notes
      });
      if (
        result !== null &&
        typeof result === 'object' &&
        'status' in result &&
        result.status === 'error' &&
        'error' in result
      ) {
        throw result.error;
      }
    } catch {
      rollback();
      toaster.error(m.wishlist_item_error());
      return false;
    }

    onUpdate?.();
    return true;
  }

  // ── Priority save ────────────────────────────────────────────────────────
  function handlePriorityChange(value: string) {
    const newPriority = value as WishlistPriority;
    const prev = item.priority;
    void saveField(
      { priority: newPriority },
      () => {
        item = { ...item, priority: newPriority };
      },
      () => {
        item = { ...item, priority: prev };
      }
    );
  }

  // ── Status save ──────────────────────────────────────────────────────────
  function handleStatusChange(value: string) {
    const newStatus = value as WishlistStatus;
    const prev = item.status;
    void saveField(
      { status: newStatus },
      () => {
        item = { ...item, status: newStatus };
      },
      () => {
        item = { ...item, status: prev };
      }
    );
  }

  // ── Notes save ───────────────────────────────────────────────────────────
  async function saveNotes(value: string): Promise<void> {
    const notes = value.trim() || null;
    const prev = item.notes;
    if (notes === prev) return;
    const saved = await saveField(
      { notes },
      () => {
        item = { ...item, notes };
      },
      () => {
        item = { ...item, notes: prev };
      }
    );
    // Throwing keeps the editor open, so the text isn't lost
    if (!saved) throw new Error(m.wishlist_item_error());
  }

  // ── Price save ───────────────────────────────────────────────────────────
  function commitPrice() {
    priceError = null;

    const trimmedDisplay = priceDisplayValue.trim();

    // Check if invalid characters were filtered out
    if (priceHasInvalidInput) {
      priceError = m.wishlist_item_price_invalid_format();
      return;
    }

    // If empty, clear the price
    if (trimmedDisplay === '') {
      const prev = item.desiredPrice;
      void saveField(
        { desiredPriceAmount: null, desiredPriceCurrency: null },
        () => {
          item = { ...item, desiredPrice: null };
        },
        () => {
          item = { ...item, desiredPrice: prev };
        }
      );
      return;
    }

    // If parsed value is negative, show error
    if (priceInputCents !== null && priceInputCents < 0) {
      priceError = m.wishlist_item_price_negative();
      return;
    }

    // If value is null but we have content, it's an edge case - treat as clearing
    if (priceInputCents === null) {
      const prev = item.desiredPrice;
      void saveField(
        { desiredPriceAmount: null, desiredPriceCurrency: null },
        () => {
          item = { ...item, desiredPrice: null };
        },
        () => {
          item = { ...item, desiredPrice: prev };
        }
      );
      return;
    }

    const amountCents = priceInputCents;
    const currency = item.desiredPrice?.currency ?? defaultCurrency;
    const prev = item.desiredPrice;

    void saveField(
      { desiredPriceAmount: amountCents as number, desiredPriceCurrency: currency },
      () => {
        item = { ...item, desiredPrice: { amount: amountCents as number, currency } };
      },
      () => {
        item = { ...item, desiredPrice: prev };
      }
    );
  }

  function handlePriceKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter') commitPrice();
    if (e.key === 'Escape') cancelField();
  }

  // ── Date save ────────────────────────────────────────────────────────────
  function handleDateSelect(date: CalendarDate | undefined) {
    if (!date) return;
    const iso = `${date.year}-${String(date.month).padStart(2, '0')}-${String(date.day).padStart(2, '0')}`;
    const prev = item.addedDate;
    void saveField(
      { addedDate: iso },
      () => {
        item = { ...item, addedDate: iso };
      },
      () => {
        item = { ...item, addedDate: prev };
      }
    );
  }

  // ── Derived Calendar DateValue for current added date ───────────────────
  const calendarValue = $derived.by(() => {
    const [y, mo, d] = item.addedDate.split('-').map(Number);
    return new CalendarDate(y, mo, d);
  });

  // ── Today as CalendarDate (max selectable) ───────────────────────────────
  const today = $derived.by(() => {
    const n = new Date();
    return new CalendarDate(n.getFullYear(), n.getMonth() + 1, n.getDate());
  });

  const editableClass =
    '-mx-1 flex min-h-8 cursor-pointer items-center rounded px-1 text-left outline-none transition-colors hover:bg-primary/15 focus-visible:ring-2 focus-visible:ring-ring';
  const rowClass = 'flex items-center justify-between gap-4 py-1.5';
</script>

<section class={cn('rounded-lg border border-border bg-card p-4 pb-2', className)}>
  <h2 class="text-base font-semibold text-foreground">{m.wishlist_item_section_in_list()}</h2>

  <div class="mt-3 pb-3">
    <span class="text-xs text-muted-foreground">{m.wishlist_field_desired_price()}</span>
    {#if activeField === 'desiredPrice'}
      <CurrencyInput
        bind:value={priceInputCents}
        bind:displayValue={priceDisplayValue}
        bind:hasInvalidInput={priceHasInvalidInput}
        symbol={regionalManager.getCurrencySymbol(item.desiredPrice?.currency ?? defaultCurrency)}
        onblur={commitPrice}
        onkeydown={handlePriceKeydown}
        placeholder={m.placeholder_amount()}
        class="w-full"
        inputClass="border-primary ring-primary/30"
        label={m.wishlist_field_desired_price()}
        autofocus
      />
      {#if priceError}
        <p class="mt-1 text-xs text-destructive" role="alert">{priceError}</p>
      {/if}
    {:else}
      <button
        type="button"
        class="{editableClass} w-full"
        onclick={activateDesiredPrice}
        aria-label={m.wishlist_item_edit_field_label({ field: m.wishlist_field_desired_price() })}
      >
        {#if item.desiredPrice}
          <span class="text-lg font-semibold text-foreground tabular-nums">
            {formatPrice(item.desiredPrice.amount, item.desiredPrice.currency)}
          </span>
        {:else}
          <span class="text-sm text-muted-foreground italic">{m.wishlist_item_price_not_set()}</span
          >
        {/if}
      </button>
    {/if}
  </div>

  <TrackedPrices
    {item}
    {wishlistId}
    {sellers}
    onRemoved={onUpdate}
    onTrackPrice={isOpenItem(item) ? onTrackPrice : undefined}
  />

  <dl class="divide-y divide-border border-t border-border text-sm text-foreground">
    {#if item.purchasedPrice}
      <div class="{rowClass} min-h-11">
        <dt class="text-muted-foreground">{m.wishlist_item_purchased_price()}</dt>
        <dd class="font-semibold tabular-nums">
          {formatPrice(item.purchasedPrice.amount, item.purchasedPrice.currency)}
        </dd>
      </div>
    {/if}
    <div class={rowClass}>
      <dt class="text-muted-foreground">{m.wishlist_field_priority()}</dt>
      <dd>
        <InPlaceSelectEdit
          value={item.priority}
          displayLabel={priorityLabel(item.priority)}
          ariaLabel={m.wishlist_item_edit_field_label({ field: m.wishlist_field_priority() })}
          options={(['HIGH', 'NORMAL', 'LOW'] as const).map((value) => ({
            value,
            label: priorityLabel(value)
          }))}
          onSave={async (v: string) => handlePriorityChange(v)}
        />
      </dd>
    </div>
    <div class={rowClass}>
      <dt class="text-muted-foreground">{m.wishlist_item_status()}</dt>
      <dd>
        <InPlaceSelectEdit
          value={item.status}
          displayLabel={statusLabel(item.status)}
          ariaLabel={m.wishlist_item_edit_field_label({ field: m.wishlist_item_status() })}
          options={(['WANTED', 'ON_ORDER', 'PURCHASED', 'IGNORED'] as const).map((value) => ({
            value,
            label: statusLabel(value)
          }))}
          onSave={async (v: string) => handleStatusChange(v)}
        />
      </dd>
    </div>
  </dl>

  {#if onPurchase && isOpenItem(item)}
    <Button class="mt-1 mb-3 h-11 w-full md:h-9" onclick={onPurchase}>
      <ShoppingCart size={16} aria-hidden="true" />
      {m.purchase_dialog_submit()}
    </Button>
  {/if}

  <dl class="divide-y divide-border border-t border-border text-sm text-foreground">
    <div class="{rowClass} min-h-11">
      <dt class="text-muted-foreground">{m.wishlist_item_wishlist_name()}</dt>
      <dd class="min-w-0 text-right break-words">{wishlistName}</dd>
    </div>
    <div class={rowClass}>
      <dt class="text-muted-foreground">{m.wishlist_item_added_date()}</dt>
      <dd>
        <Popover.Root
          bind:open={datePopoverOpen}
          onOpenChange={(open) => {
            if (!open) cancelField();
          }}
        >
          <Popover.Trigger
            class={editableClass}
            aria-label={m.wishlist_item_edit_field_label({ field: m.wishlist_item_added_date() })}
          >
            {formatDate(item.addedDate)}
          </Popover.Trigger>
          <Popover.Content class="w-auto border-border bg-card p-0" align="end">
            <Calendar
              type="single"
              value={calendarValue}
              maxValue={today}
              onValueChange={(v) => handleDateSelect(v as CalendarDate | undefined)}
            />
          </Popover.Content>
        </Popover.Root>
      </dd>
    </div>
    <div class="py-2.5">
      <dt class="text-muted-foreground">{m.wishlist_item_notes()}</dt>
      <dd>
        <InPlaceEdit
          value={item.notes ?? ''}
          placeholder={m.collection_item_not_recorded()}
          multiline={true}
          onSave={saveNotes}
        />
      </dd>
    </div>
  </dl>
</section>
