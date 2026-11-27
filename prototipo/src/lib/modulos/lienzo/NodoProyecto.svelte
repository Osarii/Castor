<script lang="ts">
  import type { NodeProps } from '@xyflow/svelte';
  import type { Proyecto } from '$lib/tipos';
  import { alternarProyecto } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import Resumen from './Resumen.svelte';

  let { data }: NodeProps = $props();
  const p = $derived(data.p as Proyecto);
</script>

<div class="proy-card" aria-label="{p.nombre}: {p.estadoTexto}. Abrir proyecto" role="button" tabindex="0"
  onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); alternarProyecto(p.id); } }}>
  <div class="fila">
    <span class="ini" style:background={p.color}>{p.iniciales}</span>
    <span class="nombre">{p.nombre}</span>
    <Icono nombre="sig" clase="flecha" />
  </div>
  <span class="estado e-{p.estado}"><i></i>{p.estadoTexto}</span>
  <Resumen texto={p.resumen.texto} filas={p.resumen.filas} pasos={p.resumen.pasos} pista="Haz clic para abrir el proyecto" />
</div>

<style>
  .proy-card {
    position: relative; width: 300px; padding: 14px; background: var(--panel); border-radius: 16px; cursor: pointer;
    box-shadow: var(--sombra-panel), 0 0 0 1px var(--linea);
  }
  .fila { display: flex; align-items: center; gap: 12px; }
  .ini { width: 40px; height: 40px; border-radius: 11px; display: grid; place-items: center; font: 700 0.875rem var(--sans); color: #fff; flex: none; }
  .nombre { flex: 1; font-weight: 700; font-size: 1.125rem; line-height: 1.15; letter-spacing: -0.025em; }
  .proy-card :global(.flecha) { width: 18px; height: 18px; color: var(--txt3); transition: transform var(--t-medio) var(--e-out), color var(--t-medio); }
  .proy-card:hover :global(.flecha) { transform: translateX(3px); color: var(--pri); }
  .estado { display: inline-flex; align-items: center; gap: 7px; margin: 10px 0 0 52px; font: 500 0.6875rem var(--mono); letter-spacing: 0.05em; text-transform: uppercase; color: var(--txt2); }
  .estado i { width: 8px; height: 8px; border-radius: 50%; }
  .e-curso i { background: var(--atn); }
  .e-ok i { background: var(--ok); }
  .e-borr i { box-shadow: inset 0 0 0 1.5px var(--txt3); }
  .e-ent i { background: var(--pri); }
  .e-nuevo i { background: var(--pri); box-shadow: 0 0 0 3px color-mix(in srgb, var(--pri) 25%, transparent); }

  /* Resumen al pasar el ratón */
  .proy-card:hover :global(.resumen) {
    opacity: 1; visibility: visible; transform: none;
    transition: opacity var(--t-medio) 0.3s, transform var(--t-medio) var(--e-out) 0.3s, visibility 0s 0.3s;
  }
</style>
