<script lang="ts">
  import { Handle, Position, type NodeProps } from '@xyflow/svelte';
  import type { Etapa } from '$lib/tipos';
  import Icono from '$lib/ui/Icono.svelte';
  import Ondas from '$lib/ui/Ondas.svelte';
  import Resumen from './Resumen.svelte';

  let { data }: NodeProps = $props();
  const e = $derived(data.e as Etapa);
  const i = $derived(data.i as number);

  let lanzamiento = $state<'listo' | 'lanzando' | 'lanzado'>('listo');
  function lanzar() {
    lanzamiento = 'lanzando';
    setTimeout(() => (lanzamiento = 'lanzado'), 1400);
  }
</script>

<!-- Los puntos de conexión van FUERA de la tarjeta animada: Svelte Flow los mide al montar
     y, si estuvieran dentro, mediría la posición del inicio de la animación (líneas cortas). -->
<div class="nodo-et" style:--i={i}>
<div class="etapa" class:lanzando={lanzamiento === 'lanzando'}>
  <Resumen texto={e.resumen.texto} filas={e.resumen.filas} />
  <div class="cab"><i class="c-{lanzamiento === 'lanzado' ? 'ok' : e.estado}"></i>{e.tipo}{#if e.mono}<span class="mono">{e.mono}</span>{/if}</div>
  {#if e.vista}
    <div class="vista">
      {#if e.vista.tipo === 'ondas'}
        <div class="v-ondas"><Ondas n={48} semilla={e.vista.semilla} pista={e.vista.pista} alto={74} patron={(k) => k % 12 < 8} /></div>
      {:else if e.vista.tipo === 'lista'}
        <div class="v-lista">{#each e.vista.items as it (it.texto)}<span class:w={it.alerta}><i></i>{it.texto}</span>{/each}</div>
      {:else if e.vista.tipo === 'esquema'}
        <svg class="v-esq" viewBox="0 0 236 74" preserveAspectRatio="none" aria-hidden="true">
          <rect x="14" y="20" width="56" height="34" rx="6" fill="none" stroke="currentColor" opacity=".35" />
          <rect x="90" y="12" width="56" height="50" rx="6" fill="none" stroke="#7CB342" />
          <rect x="166" y="20" width="56" height="34" rx="6" fill="none" stroke="currentColor" opacity=".35" />
          <path d="M70 37h20M146 37h20" stroke="currentColor" opacity=".35" />
        </svg>
      {:else}
        <div class="v-grande">{e.vista.valor}<small>{e.vista.nota}</small></div>
      {/if}
    </div>
  {/if}
  <div class="cuerpo">
    <div class="tit">{e.titulo}</div>
    {#if e.meta}<div class="meta">{e.meta}</div>{/if}
    {#if e.lanzar}
      <div class="acc">
        <button class="btn btn-pri nodrag" disabled={lanzamiento !== 'listo'} onclick={lanzar}>
          <Icono nombre="play" />{lanzamiento === 'listo' ? 'Lanzar' : lanzamiento === 'lanzando' ? 'Lanzando…' : 'En marcha'}
        </button>
        <button class="btn nodrag">Revisar</button>
      </div>
    {/if}
  </div>
</div>
  <Handle type="target" position={Position.Left} isConnectable={false} class="puerto" />
  {#if !data.ultima}<Handle type="source" position={Position.Right} isConnectable={false} class="puerto" />{/if}
</div>

<style>
  .nodo-et { position: relative; width: 260px; }
  /* Los puntos solo aparecen con un fundido (la opacidad no altera su posición) */
  .nodo-et :global(.puerto) { animation: puerto-entra 0.3s both; animation-delay: calc(300ms + var(--i) * 80ms); }
  @keyframes puerto-entra { from { opacity: 0; } }
  :global(.svelte-flow__node.saliendo) .nodo-et :global(.puerto) { opacity: 0; transition: opacity 0.12s; }
  .etapa {
    position: relative; width: 100%; background: var(--bloque); border-radius: 16px; text-align: left;
    box-shadow: var(--sombra), 0 0 0 1px var(--line);
    animation: etapa-entra 0.55s var(--e-out) both; animation-delay: calc(120ms + var(--i) * 80ms);
  }
  @keyframes etapa-entra { from { opacity: 0; transform: translateX(-28px) scale(0.96); } }
  :global(.svelte-flow__node.saliendo) .etapa { animation: etapa-sale 0.17s ease-in forwards; }
  @keyframes etapa-sale { to { opacity: 0; transform: translateX(-16px) scale(0.97); } }
  :global(.svelte-flow__node.selected) .etapa { box-shadow: var(--sombra), 0 0 0 2px var(--lima); }

  .cab { display: flex; align-items: center; gap: 8px; padding: 10px 12px 0; font: 500 11px var(--mono); letter-spacing: 0.04em; color: var(--tx-3); }
  .cab i { width: 8px; height: 8px; border-radius: 50%; }
  .cab .mono { margin-left: auto; }
  .c-ok { background: var(--lima); }
  .c-curso { background: var(--ambar); }
  .c-borr { background: transparent; box-shadow: inset 0 0 0 1.5px var(--tx-3); }
  .c-ent { background: var(--azul); }
  .c-nuevo { background: var(--lima); }
  .vista { margin: 10px 12px 0; height: 74px; border-radius: 10px; background: var(--bloque-2); overflow: hidden; position: relative; color: var(--tx); }
  .v-ondas { padding: 0 10px; }
  .v-lista { padding: 9px 10px; display: grid; gap: 6px; }
  .v-lista span { display: flex; gap: 6px; align-items: center; font-size: 11.5px; color: var(--tx-2); }
  .v-lista i { width: 10px; height: 10px; border-radius: 3px; background: var(--salvia); opacity: 0.6; }
  .v-lista .w i { background: var(--ambar); opacity: 1; }
  .v-esq { position: absolute; inset: 0; width: 100%; height: 100%; }
  .v-grande { display: grid; place-items: center; align-content: center; height: 100%; font: 700 34px/1 var(--sans); letter-spacing: -0.03em; }
  .v-grande small { font: 500 11px var(--mono); color: var(--tx-3); letter-spacing: 0.04em; margin-top: 4px; }
  .lanzando .vista::after { content: ''; position: absolute; inset: 0; background: linear-gradient(90deg, transparent, rgba(124, 179, 66, 0.35), transparent); animation: barrido 1s linear infinite; }
  @keyframes barrido { from { transform: translateX(-100%); } to { transform: translateX(100%); } }
  .cuerpo { padding: 10px 12px 12px; }
  .tit { font-weight: 600; font-size: 15px; line-height: 1.25; letter-spacing: -0.01em; }
  .meta { color: var(--tx-3); font-size: 12.5px; margin-top: 3px; }
  .acc { display: flex; gap: 6px; margin-top: 10px; }

  .etapa:hover :global(.resumen) {
    opacity: 1; visibility: visible; transform: none;
    transition: opacity 0.2s 0.3s, transform 0.35s var(--e-out) 0.3s, visibility 0s 0.3s;
  }
</style>
