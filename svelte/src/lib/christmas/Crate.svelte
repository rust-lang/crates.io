<!--
  @component
  Draws a wooden crate inside an SVG.
-->
<script lang="ts">
  interface Props {
    /** The left edge. */
    x: number;
    /** The bottom edge. */
    y: number;
    /** The width in SVG units. */
    size: number;
    /** Color of the ribbon. Without it, the crate has no ribbon. */
    ribbon?: string;
    /** Adds a bow in the color of the ribbon. */
    bow?: boolean;
  }

  let { x, y, size, ribbon, bow = false }: Props = $props();
</script>

<g transform="translate({x} {y}) scale({size / 100}) translate(0 -92)">
  <path fill="#f3c566" d="M0 14 10 0h80l10 14z" />
  <path fill="#d99a35" d="M0 14h100v78H0z" />
  <path stroke="#b87a22" stroke-width="3" d="M12 40h76M12 66h76" />
  <path fill="#c4852a" d="m12 80 68-54h8v0L20 80z" />
  <path fill="#e9b04c" d="M0 14h100v12H0zM0 80h100v12H0z" />
  <path fill="#e4a842" d="M0 14h13v78H0zM87 14h13v78H87z" />
  <path fill="#9a6318" d="M0 26h100v2H0zM5 19h3v3H5zM92 19h3v3h-3zM5 84h3v3H5zM92 84h3v3h-3z" />
  {#if ribbon}
    <path fill={ribbon} d="M42 14h16v78H42zM42 14l2-14h12l2 14z" />
    <path fill="#000" opacity=".22" d="M55 14h3v78h-3z" />
  {/if}
  {#if ribbon && bow}
    <g fill={ribbon}>
      <path d="M50 1C38-22 14-24 16-8 17 2 36 5 50 1ZM50 1C62-22 86-24 84-8 83 2 64 5 50 1Z" />
      <path d="M46 0 30 20l9-1 3 8L54 2ZM54 0l16 20-9-1-3 8L46 2Z" />
    </g>
    <path fill="#000" opacity=".22" d="M50 1C42-8 28-13 24-8c2 7 14 9 26 9ZM50 1c8-9 22-14 26-9-2 7-14 9-26 9Z" />
    <rect x="44" y="-5" width="12" height="11" rx="4" fill={ribbon} />
  {/if}
</g>
