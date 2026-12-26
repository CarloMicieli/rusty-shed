<script lang="ts">
  import type { DecoderStockView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { decoderLabel, interfaceLabel } from '../utils/digital-vehicles';

  interface Props {
    inventory: DecoderStockView[];
  }

  const { inventory }: Props = $props();

  const headClass = 'border-b border-border px-3 py-2 text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-3 align-middle';
  const numberClass = `${cellClass} text-right tabular-nums`;
</script>

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class="{headClass} text-left">{m.dcc_management_decoder_label()}</th>
        <th scope="col" class="{headClass} hidden text-left @lg:table-cell">
          {m.decoder_stock_socket()}
        </th>
        <th scope="col" class="{headClass} text-right">{m.decoder_stock_available()}</th>
        <th scope="col" class="{headClass} text-right">{m.decoder_stock_installed()}</th>
        <th scope="col" class="{headClass} text-right">{m.decoder_stock_total()}</th>
      </tr>
    </thead>
    <tbody>
      {#each inventory as { decoder, available, installed, total } (decoder.id)}
        {const socket = $derived(interfaceLabel(decoder.decoder_interface) ?? '—')}
        <tr class="hover:bg-muted/50">
          <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
            <span class="text-base font-medium text-foreground">
              {decoderLabel(decoder.manufacturer, decoder.product_code, decoder.decoder_type)}
            </span>
            <span class="block text-muted-foreground @lg:hidden">{socket}</span>
          </th>
          <td class="{cellClass} hidden @lg:table-cell">{socket}</td>
          <td class={[numberClass, available === 0 && 'text-muted-foreground']}>{available}</td>
          <td class={numberClass}>{installed}</td>
          <td class="{numberClass} font-semibold text-foreground">{total}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
