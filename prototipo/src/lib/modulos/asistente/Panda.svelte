<script lang="ts">
  import type { Estado } from './modelo';
  import type { Postura } from './paseo';
  let { estado = 'reposo', postura = 'sentado', izquierda = false, animar = false }: { estado?: Estado; postura?: Postura; izquierda?: boolean; animar?: boolean } = $props();
</script>

<!-- Dibujo propio de cuerpo entero: antifaz, orejas claras, patas oscuras y cola anillada. -->
<svg viewBox="0 0 100 100" aria-hidden="true" class:izquierda={!izquierda} class:activo={animar} class:caminando={postura === 'caminando'} class:saludando={postura === 'saludando'} class:senalando={postura === 'senalando'} class:dormido={postura === 'dormido'}>
  <g class="cola">
    <path d="M65 77C94 92 99 54 85 48c-10-4-19 6-10 13 9 8 13 18-6 15" fill="var(--pri)" stroke="var(--panda-oscuro, #292124)" stroke-width="3" />
    <path d="m87 51-12 8m19 5-12 3m6 14-10-8" stroke="var(--panda-oscuro, #292124)" stroke-width="6" />
  </g>
  <g class="cuerpo">
    <path d="M27 53Q13 67 24 85h39Q75 65 57 53" fill="var(--pri)" stroke="var(--panda-oscuro, #292124)" stroke-width="2" />
    <ellipse cx="43" cy="74" rx="17" ry="14" fill="var(--panda-oscuro, #292124)" />
    <path class="pata pata-a" d="M24 73q-6 11 1 17h13V75" fill="var(--panda-oscuro, #292124)" />
    <path class="pata pata-b" d="M49 75v15h14q7-8-1-18" fill="var(--panda-oscuro, #292124)" />
    <path class="brazo" d="M25 58q-15 9-5 18l10-9" fill="var(--panda-oscuro, #292124)" />
    <g class="cabeza">
      <path d="M16 29 13 8Q25 4 33 20M55 20Q66 3 76 9l-5 23" fill="var(--pri)" stroke="var(--panda-oscuro, #292124)" stroke-width="3" stroke-linejoin="round" />
      <path d="m19 23-1-10 10 9m33 0 9-9-1 11" fill="var(--panda-claro, #fff2df)" />
      <path d="M12 37C12 11 74 10 76 37c6 31-69 33-64 0" fill="var(--pri)" />
      <path d="m15 31 20 8-8 17Q9 50 15 31m58 0-20 8 8 17q18-6 12-25M28 48q16-15 32 0-1 16-16 16T28 48" fill="var(--panda-claro, #fff2df)" />
      {#if postura === 'dormido'}<path d="m24 39 5 3 5-3m20 0 5 3 5-3" fill="none" stroke="var(--panda-oscuro, #292124)" stroke-width="3" stroke-linecap="round" />
      {:else}<ellipse cx="31" cy="40" rx="3" ry="4" fill="var(--panda-oscuro, #292124)" /><ellipse cx="61" cy="40" rx="3" ry="4" fill="var(--panda-oscuro, #292124)" />{/if}
      <path d="m40 48 9 0-4 5Z" fill="var(--panda-oscuro, #292124)" />
      {#if estado === 'respondiendo'}<ellipse cx="45" cy="58" rx="4" ry="3" fill="var(--panda-oscuro, #292124)" />{:else}<path d="m40 56 5 3 5-3" fill="none" stroke="var(--panda-oscuro, #292124)" stroke-width="2" stroke-linecap="round" />{/if}
    </g>
  </g>
</svg>

<style>
  svg{width:100%;height:100%;flex:none;pointer-events:none;overflow:visible}path,ellipse{pointer-events:visiblePainted}.izquierda{transform:scaleX(-1)}
  .cola{transform-origin:68px 77px}.cabeza{transform-origin:45px 55px}.brazo{transform-origin:27px 60px}.pata{transform-origin:43px 75px}
  .activo.caminando .cola{animation:cola .6s ease-in-out infinite alternate}.activo.caminando .pata-a{animation:paso .35s linear infinite alternate}.activo.caminando .pata-b{animation:paso .35s linear infinite alternate-reverse}
  .activo.saludando .brazo{animation:saludo .5s ease-in-out 4 alternate}.senalando .brazo{transform:rotate(110deg)}.dormido .cabeza{transform:translateY(7px) rotate(-8deg)}
  .caminando .cabeza{transform:translateX(-3px) rotate(-4deg)}.dormido .cuerpo{transform:translateY(9px) scaleY(.86);transform-origin:45px 90px}
  @keyframes cola{to{transform:rotate(-14deg)}}@keyframes paso{to{transform:translateY(-5px) rotate(12deg)}}@keyframes saludo{to{transform:rotate(140deg)}}
  @media(prefers-reduced-motion:reduce){svg *{animation:none!important}}
  :global([data-oculta]) svg *,:global([data-estimulacion='reducida']) svg *{animation:none!important}
</style>
