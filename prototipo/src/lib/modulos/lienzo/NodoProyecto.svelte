<script lang="ts">
  import { Handle, Position, type NodeProps } from '@xyflow/svelte';
  import type { Proyecto } from '$lib/tipos';
  import { alternarProyecto } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import Resumen from './Resumen.svelte';

  let { data }: NodeProps = $props();
  const p = $derived(data.p as Proyecto);
  const abierto = $derived(data.abierto as boolean);
</script>

<div class="nodo-pc">
<div class="proy-card" class:abierto aria-label="{p.nombre}: {p.estadoTexto}" role="button" tabindex="0" aria-expanded={abierto}
  onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); alternarProyecto(p.id); } }}>
  <div class="fila">
    <span class="ini" style:background={p.color}>{p.iniciales}</span>
    <span class="nombre">{p.nombre}</span>
    <Icono nombre="sig" clase="flecha" />
  </div>
  <span class="estado e-{p.estado}"><i></i>{p.estadoTexto}</span>
  <Resumen texto={p.resumen.texto} filas={p.resumen.filas} pasos={p.resumen.pasos} pista="Haz clic para ver su flujo" />
</div>
  <Handle type="source" position={Position.Right} isConnectable={false} class="puerto" />
</div>

<style>
  .proy-card {
    position: relative; width: 300px; padding: 14px; background: var(--bloque); border-radius: 16px; cursor: pointer;
    box-shadow: var(--sombra), 0 0 0 1px var(--line); transition: box-shadow 0.25s;
  }
  .proy-card.abierto { box-shadow: var(--sombra), 0 0 0 2px var(--lima); }
  .fila { display: flex; align-items: center; gap: 12px; }
  .ini { width: 40px; height: 40px; border-radius: 11px; display: grid; place-items: center; font: 700 14px var(--sans); color: #0b2414; flex: none; }
  .nombre { flex: 1; font-weight: 700; font-size: 18px; line-height: 1.15; letter-spacing: -0.025em; }
  .proy-card :global(.flecha) { width: 18px; height: 18px; color: var(--tx-3); transition: transform 0.4s var(--e-out), color 0.2s; }
  .proy-card.abierto :global(.flecha) { transform: rotate(90deg); color: var(--lima); }
  .estado { display: inline-flex; align-items: center; gap: 7px; margin: 10px 0 0 52px; font: 500 11px var(--mono); letter-spacing: 0.05em; text-transform: uppercase; color: var(--tx-2); }
  .estado i { width: 8px; height: 8px; border-radius: 50%; }
  .e-curso i { background: var(--ambar); }
  .e-ok i { background: var(--lima); }
  .e-borr i { box-shadow: inset 0 0 0 1.5px var(--tx-3); }
  .e-ent i { background: var(--azul); }
  .e-nuevo i { background: var(--lima); box-shadow: 0 0 0 3px rgba(124, 179, 66, 0.25); }

  /* Resumen al pasar el ratón: solo con la tarjeta cerrada y si no hay otro proyecto abierto */
  .proy-card:not(.abierto):hover :global(.resumen) {
    opacity: 1; visibility: visible; transform: none;
    transition: opacity 0.2s 0.3s, transform 0.35s var(--e-out) 0.3s, visibility 0s 0.3s;
  }
  :global(.hay-abierto) .proy-card:not(.abierto) :global(.resumen) { display: none; }
  .nodo-pc { position: relative; width: 300px; }
  .nodo-pc :global(.puerto) { opacity: 0; transition: opacity 0.3s; }
  .nodo-pc:has(.abierto) :global(.puerto) { opacity: 1; }
</style>
