<script lang="ts" module>
  import { findSymbol, symbolName, type SymbolVehicle } from './find-symbol';

  const urls = new Map(
    Object.entries(
      import.meta.glob<string>('./symbols/*/*.svg', {
        query: '?url',
        import: 'default',
        eager: true
      })
    ).map(([path, url]) => [symbolName(path), url])
  );
</script>

<script lang="ts">
  interface Props {
    vehicle: SymbolVehicle;
    class?: string;
  }

  const { vehicle, class: className }: Props = $props();

  const name = $derived(findSymbol((candidate) => urls.has(candidate), vehicle));
</script>

<!--
  A symbol in its usual colours, for long lists: unlike RollingStockSymbol it is loaded when it
  comes into view, and adds a single element to the page.
-->
<img
  src={urls.get(name)}
  alt=""
  width="280"
  height="60"
  loading="lazy"
  decoding="async"
  data-symbol={name}
  class={['h-auto shrink-0', className]}
/>
