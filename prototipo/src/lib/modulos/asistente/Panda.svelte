<script lang="ts">
  import type { Estado } from './modelo';
  let { estado = 'reposo' }: { estado?: Estado } = $props();
</script>

<!-- Silueta original: orejas, antifaz claro y cola anillada de panda rojo. -->
<svg viewBox="0 0 96 80" aria-hidden="true" class:pensando={estado === 'pensando'} class:escuchando={estado === 'escuchando'}>
  <path class="cola" d="M66 67C91 76 96 47 78 44c-12-2-18 9-10 13 6 3 11-3 9-6" fill="none" stroke="var(--pri)" stroke-width="13" stroke-linecap="round" />
  <path d="m83 47 4 9m-10 9 5 7" fill="none" stroke="var(--txt)" stroke-width="5" />
  <path d="M20 62c0-19 45-20 45 0v10H20Z" fill="var(--txt)" />
  <path d="M18 30 13 8Q26 2 34 20M55 20Q64 2 76 9l-6 23" fill="var(--pri)" stroke="var(--txt)" stroke-width="3" stroke-linejoin="round" />
  <path d="m20 20 2-8 8 10m31 0 8-10 1 10" fill="var(--sobre-pri)" />
  <path d="M13 38C12 7 74 7 76 38c4 28-65 32-63 0" fill="var(--pri)" />
  <path d="m17 31 18 9-7 15q-15-4-11-24m55 0-18 9 7 15q15-4 11-24" fill="var(--sobre-pri)" />
  <path d="M28 49q16-16 32 0-2 17-16 16T28 49" fill="var(--sobre-pri)" />
  {#if estado === 'reposo'}
    <path d="m26 38 7 2m23 0 7-2" stroke="var(--txt)" stroke-width="3" stroke-linecap="round" />
  {:else}<circle cx="30" cy="39" r="3" fill="var(--txt)" /><circle cx="59" cy="39" r="3" fill="var(--txt)" />{/if}
  <path d="m40 48 9 0-4 5Z" fill="var(--txt)" />
  {#if estado === 'respondiendo'}<ellipse cx="45" cy="58" rx="4" ry="3" fill="var(--txt)" />{:else}<path d="m40 57 5 2 5-2" fill="none" stroke="var(--txt)" stroke-width="2" stroke-linecap="round" />{/if}
</svg>

<style>
  svg{width:3.5rem;height:3rem;flex:none}.pensando .cola{transform-origin:70px 60px;animation:cola 1.5s ease-in-out infinite alternate}.escuchando{transform:rotate(-5deg)}
  @keyframes cola{to{transform:rotate(-12deg)}}
  @media(prefers-reduced-motion:reduce){.pensando .cola{animation:none}}
  :global([data-oculta]) .cola,:global([data-estimulacion='reducida']) .cola{animation:none}
</style>
