<script lang="ts">
  import X from '@lucide/svelte/icons/x';
  import type { PublicationStatus } from '#lib/bindings.ts';
  import { Button, DatePickerInput, Textarea } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    status: PublicationStatus;
    acquiredAt: string | null;
    notes: string;
    acquiredError?: string;
    disabled?: boolean;
  }

  let {
    status,
    acquiredAt = $bindable(),
    notes = $bindable(),
    acquiredError,
    disabled = false
  }: Props = $props();

  const id = $props.id();
  const labelClass = 'text-[10px] font-bold text-muted-foreground uppercase';
</script>

<div class="space-y-4">
  {#if status === 'OWNED'}
    <div class="space-y-1">
      <label for={`${id}-acquired`} class={labelClass}>{m.publications_acquired_at()}</label>
      <div class="flex items-center gap-2">
        <DatePickerInput
          id={`${id}-acquired`}
          class="h-10"
          align="start"
          placeholder={m.publications_acquired_placeholder()}
          bind:value={acquiredAt}
          aria-invalid={acquiredError ? 'true' : undefined}
          aria-describedby={acquiredError ? `${id}-acquired-error` : undefined}
          {disabled}
        />
        {#if acquiredAt}
          <Button
            variant="ghost"
            size="icon"
            class="size-11 shrink-0 md:size-9"
            aria-label={m.publications_acquired_clear()}
            title={m.publications_acquired_clear()}
            {disabled}
            onclick={() => (acquiredAt = null)}
          >
            <X size={16} aria-hidden="true" />
          </Button>
        {/if}
      </div>
      {#if acquiredError}<p id={`${id}-acquired-error`} class="text-xs text-destructive">
          {acquiredError}
        </p>{/if}
    </div>
  {/if}
  <div class="space-y-1">
    <label for={`${id}-notes`} class={labelClass}>{m.publications_notes()}</label>
    <Textarea
      id={`${id}-notes`}
      class="rounded-sm bg-background"
      bind:value={() => notes, (value) => (notes = value ?? '')}
      {disabled}
    />
  </div>
</div>
