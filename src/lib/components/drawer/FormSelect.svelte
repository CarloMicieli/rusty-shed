<script lang="ts">
  import * as Select from '#lib/components/ui/select/index.ts';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
  import SelectOptionLabel from '#lib/components/SelectOptionLabel.svelte';
  import type { CreateOption, SelectOption } from '#lib/types/select-option.ts';
  import { Button } from '#lib/components/index.ts';
  import Plus from '@lucide/svelte/icons/plus';
  import type { Component, Snippet } from 'svelte';

  interface Props {
    label: string;
    options?: SelectOption[];
    value?: string | null;
    isSearchable?: boolean;
    placeholder?: string;
    emptyOption?: SelectOption;
    icon?: Component<{ size?: number; class?: string }>;
    disabled?: boolean;
    error?: string;
    /** Help below the field, where an error takes its place */
    hint?: string;
    required?: boolean;
    id?: string;
    /** Optional custom rendering for each list item */
    item?: Snippet<[SelectOption]>;
    /** Optional custom rendering for the trigger content */
    trigger?: Snippet<[SelectOption | undefined]>;
    /** Optional quick-add action displayed to the right of the select */
    onQuickAdd?: () => void;
    /** Accessible label for the quick-add action */
    quickAddLabel?: string;
    /** Lets the user add what was typed in the search */
    onCreate?: CreateOption;
    /** Classes of the list, such as its layer over a dialog */
    contentClass?: string;
  }

  let {
    label,
    options = [],
    value = $bindable<string | null>(''),
    isSearchable = false,
    placeholder = '—',
    emptyOption,
    icon,
    disabled = false,
    error,
    hint,
    required,
    id,
    item,
    trigger,
    onQuickAdd,
    quickAddLabel,
    onCreate,
    contentClass
  }: Props = $props();

  const selectedOption = $derived(options.find((o) => o.value === value));
  const componentId = $props.id();
  const fieldId = $derived(id ?? `drawer-select-${componentId}`);
  const describedBy = $derived(error ? `${fieldId}-error` : hint ? `${fieldId}-hint` : undefined);
</script>

<div class="space-y-1">
  <label for={fieldId} class="text-[10px] font-bold text-muted-foreground uppercase">
    {label}{required ? ' *' : ''}
  </label>
  <div class="flex items-center gap-2">
    <div class="min-w-0 flex-1">
      {#if isSearchable}
        <SearchableSelect
          id={fieldId}
          {options}
          bind:value={value as string}
          {placeholder}
          {emptyOption}
          {disabled}
          {icon}
          {item}
          {trigger}
          {contentClass}
          {onCreate}
          addLabel={onQuickAdd ? quickAddLabel : undefined}
          aria-invalid={error ? 'true' : undefined}
          aria-describedby={describedBy}
        />
      {:else}
        <Select.Root
          type="single"
          value={value || undefined}
          {disabled}
          onValueChange={(v) => (value = v)}
        >
          <Select.Trigger
            id={fieldId}
            aria-invalid={error ? 'true' : undefined}
            aria-describedby={describedBy}
            class="w-full rounded-sm border border-border bg-background px-3 text-foreground data-[size=default]:h-11 sm:data-[size=default]:h-10"
          >
            {#if trigger}
              {@render trigger(selectedOption)}
            {:else if value}
              {#if selectedOption}<SelectOptionLabel option={selectedOption} />{/if}
            {:else}
              <span class="text-muted-foreground">{placeholder}</span>
            {/if}
          </Select.Trigger>
          <Select.Content class={contentClass}>
            {#each options as opt, index (opt.value)}
              {#if opt.group && opt.group !== options[index - 1]?.group}
                <Select.Label>{opt.group}</Select.Label>
              {/if}
              <Select.Item value={opt.value} label={opt.label}>
                {#if item}
                  {@render item(opt)}
                {:else}
                  <SelectOptionLabel option={opt} />
                {/if}
              </Select.Item>
            {/each}
          </Select.Content>
        </Select.Root>
      {/if}
    </div>

    {#if onQuickAdd}
      <Button
        type="button"
        size="icon-lg"
        variant="outline"
        class="variant-steampunk-lever size-11 rounded-sm border border-border bg-card p-0 text-muted-foreground shadow-none transition-all duration-150 ease-out hover:border-primary hover:bg-primary/10 hover:text-primary sm:size-10"
        aria-label={quickAddLabel ?? label}
        onclick={onQuickAdd}
      >
        <Plus size={16} />
      </Button>
    {/if}
  </div>
  {#if error}
    <p id={`${fieldId}-error`} class="text-xs text-destructive">{error}</p>
  {:else if hint}
    <p id={`${fieldId}-hint`} class="text-xs text-muted-foreground">{hint}</p>
  {/if}
</div>
