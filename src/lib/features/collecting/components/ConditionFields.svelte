<script lang="ts">
  /** What can be told about one model that was bought. All of it is optional. */
  import { Textarea } from '#lib/components/index.ts';
  import { FormSelect } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    boxConditionOptions,
    modelConditionOptions,
    purchaseConditionOptions
  } from '#lib/utils/enum-options.ts';

  interface Props {
    /** Starts the ids of the fields, where there are several models */
    id?: string;
    purchaseCondition: string | null;
    modelCondition: string | null;
    boxCondition: string | null;
    notes: string;
    disabled?: boolean;
  }

  let {
    id = '',
    purchaseCondition = $bindable(),
    modelCondition = $bindable(),
    boxCondition = $bindable(),
    notes = $bindable(),
    disabled = false
  }: Props = $props();

  const idOf = (field: string) => (id ? `${id}-${field}` : field);
</script>

<div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
  <FormSelect
    id={idOf('purchase-condition')}
    label="{m.add_model_purchase_condition()} {m.add_model_optional()}"
    options={purchaseConditionOptions()}
    bind:value={purchaseCondition}
    placeholder={m.form_new_model_select_placeholder()}
    {disabled}
  />
  <FormSelect
    id={idOf('model-condition')}
    label="{m.add_model_model_condition()} {m.add_model_optional()}"
    options={modelConditionOptions()}
    bind:value={modelCondition}
    placeholder={m.form_new_model_select_placeholder()}
    {disabled}
  />
  <FormSelect
    id={idOf('box-condition')}
    label="{m.add_model_box_condition()} {m.add_model_optional()}"
    options={boxConditionOptions()}
    bind:value={boxCondition}
    placeholder={m.form_new_model_select_placeholder()}
    {disabled}
  />
</div>
<div>
  <label for={idOf('notes')} class="text-[10px] font-bold text-muted-foreground uppercase">
    {m.add_model_notes()}
    {m.add_model_optional()}
  </label>
  <Textarea
    id={idOf('notes')}
    bind:value={notes}
    rows={3}
    maxlength={2000}
    placeholder={m.add_model_notes_placeholder()}
    class="w-full"
    {disabled}
  />
</div>
