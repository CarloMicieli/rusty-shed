<script lang="ts">
  /**
   * The app icon as a flat mark: half a spoked wheel, and half a shed with its braced door.
   * The wheel has the colour of the text around it, and the shed the one of the sidebar text.
   */
  interface Props {
    size?: number;
    class?: string;
  }

  let { size = 32, class: className = '' }: Props = $props();
</script>

<svg
  class={className}
  width={size}
  height={size}
  viewBox="0 0 48 48"
  fill="currentColor"
  aria-hidden="true"
>
  <!-- Rim and hub -->
  <path d="M22 4A20 20 0 0 0 22 44V39.5A15.5 15.5 0 0 1 22 8.5ZM22 18.5A5.5 5.5 0 0 0 22 29.5Z" />
  <!-- Spokes -->
  <path
    d="M19.5 28.3L14 37.9M17.7 26.5L8.1 32M17 24H6M17.7 21.5L8.1 16M19.5 19.7L14 10.1"
    stroke="currentColor"
    stroke-width="2.5"
  />
  <g class="text-sidebar-foreground">
    <!-- Roof -->
    <path d="M25 3.5L47 9.5V14L25 8Z" />
    <!-- Door, open between its braces -->
    <path
      fill-rule="evenodd"
      d="M25 10.8L44 16V44H25ZM30.3 15.3L39.1 18.2L34.5 25.9ZM30.1 41H38.9L34.5 31.7ZM28 18.2V37.7L32.8 28.8ZM41 21.4V37.7L36.2 28.8Z"
    />
  </g>
</svg>
