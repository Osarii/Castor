<script lang="ts">
  import type { Estado } from './modelo';
  let { estado = 'reposo' }: { estado?: Estado } = $props();
</script>

<!-- Origami original: cada plano termina en una arista, sin curvas ni recursos externos. -->
<svg viewBox="0 0 100 100" aria-hidden="true">
  <path fill="var(--txt2)" d="M12 43 9 9 30 16 40 29 60 29 70 16 91 9 88 43 95 62 78 83 50 94 22 83 5 62Z" />
  <path fill="var(--panda-pliegue)" d="m9 9 21 7 10 13-22 10ZM91 9 70 16 60 29l22 10ZM5 62l19 14 26 18-28-11Zm90 0L76 76 50 94l28-11ZM40 29h20L50 62Z" />
  <path fill="var(--panda-claro)" d="m15 17 12 5-9 17Zm70 0-12 5 9 17ZM12 48l25 8-13 20-12-12Zm76 0-25 8 13 20 12-12ZM30 76l20-14 20 14-20 14Z" />
  <path fill="var(--panda-claro)" d="m21 41 16-6 5 12-14-2Zm58 0-16-6-5 12 14-2Z" />
  <g fill="var(--panda-oscuro)">
    {#if estado === 'listo'}
      <path d="m26 53 6-4 6 4-3 3-3-2-3 2Zm36 0 6-4 6 4-3 3-3-2-3 2Z" />
    {:else}
      <path d="M28 49h7v10h-7Zm37 0h7v10h-7Z" />
    {/if}
    <path d="m42 67 8-3 8 3-8 7Zm5 9h6v4h-6Z" />
    {#if estado === 'error'}<path d="m24 43 15 3-1 4-15-3Zm52 0-15 3 1 4 15-3Z" />{/if}
  </g>
  <g fill="none" stroke="var(--txt)" stroke-width="4" stroke-linejoin="round">
    {#if estado === 'esperando'}<path d="M40 7v12m20-12v12" />
    {:else if estado === 'ejecutando'}<path d="M40 13h20m-7-7 7 7-7 7" />
    {:else if estado === 'listo'}<path d="m40 12 7 7L61 5" />
    {:else if estado === 'error'}<path d="M50 3v10m0 4v4" />
    {:else if estado === 'leyendo'}<path d="m42 17 16-12m-16 8v5h5" />
    {:else if estado === 'pensando' || estado === 'comprobando'}<path d="M37 13h4m7 0h4m7 0h4" />{/if}
  </g>
</svg>

<style>
  svg{display:block;width:100%;height:100%;flex:none;pointer-events:none}
</style>
