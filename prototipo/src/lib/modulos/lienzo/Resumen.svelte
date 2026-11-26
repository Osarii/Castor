<script lang="ts">
  import type { Fila } from '$lib/tipos';
  let { texto, filas, pasos, pista }: { texto: string; filas: Fila[]; pasos?: number; pista?: string } = $props();
</script>

<!-- Mini resumen que aparece al pasar el ratón (lo muestra el CSS del nodo) -->
<div class="resumen" role="tooltip">
  <p>{texto}</p>
  {#if pasos !== undefined}
    <span class="pasos">{#each [0, 1, 2, 3] as k (k)}<i class:on={k < pasos}></i>{/each}</span>
  {/if}
  <dl>
    {#each filas as f (f.dt)}<dt>{f.dt}</dt><dd class:alerta={f.alerta}>{f.dd}</dd>{/each}
  </dl>
  {#if pista}<span class="pista">{pista}</span>{/if}
</div>

<style>
  .resumen {
    position: absolute; left: 0; top: calc(100% + 10px); width: 320px; z-index: 5; cursor: default; pointer-events: none;
    background: var(--panel); border-radius: 16px; padding: 16px; box-shadow: var(--sombra-panel), 0 0 0 1px var(--linea);
    font-size: 0.8125rem; color: var(--txt2); text-align: left;
    opacity: 0; visibility: hidden; transform: translateY(-6px) scale(0.98); transform-origin: top left;
    transition: opacity 0.15s, transform 0.2s, visibility 0s 0.2s;
  }
  p { margin: 0 0 12px; color: var(--txt); font-size: 0.875rem; font-weight: 500; line-height: 1.4; }
  .pasos { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; margin-bottom: 12px; }
  .pasos i { height: 6px; border-radius: 3px; background: var(--panel); }
  .pasos i.on { background: var(--pri); }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 5px 14px; margin: 0; }
  dt { font: 500 0.6875rem var(--mono); letter-spacing: 0.05em; text-transform: uppercase; color: var(--txt3); padding-top: 1px; }
  dd { margin: 0; }
  dd.alerta { color: var(--atn); }
  .pista { display: inline-block; margin-top: 12px; padding: 4px 10px; border-radius: 8px; background: var(--panel); color: var(--txt); font-size: 0.75rem; font-weight: 600; }
</style>
