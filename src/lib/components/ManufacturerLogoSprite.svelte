<script lang="ts">
  import { manufacturerLogos } from '#lib/state/manufacturer-logos.svelte.ts';
</script>

<!-- The symbols that every ManufacturerLogo refers to -->
<svg class="absolute size-0" aria-hidden="true" focusable="false">
  <!-- eslint-disable-next-line svelte/no-at-html-tags -- only the seed writes them, and `seed:check` allows nothing but shapes -->
  {@html manufacturerLogos.symbols}
</svg>
