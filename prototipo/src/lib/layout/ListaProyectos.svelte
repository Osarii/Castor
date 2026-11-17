<script lang="ts">
  // Barra de Proyectos agrupada por dispositivo de la cuenta (Esta Mac, PC Windows…).
  // Cada proyecto muestra debajo sus tareas en vivo.
  import { nav, proyectos, dispositivos, ir, alternarPlegado } from '$lib/estado';
  import type { Dispositivo, EstadoTarea, Proyecto } from '$lib/tipos';
  import type { NombreIcono } from '$lib/iconos';
  import Icono from '$lib/ui/Icono.svelte';
  import Nav from '$lib/ui/Nav.svelte';

  type Fila =
    | { id: string; tipo: 'disp'; d: Dispositivo; cuenta: number; plegado: boolean }
    | { id: string; tipo: 'proy'; p: Proyecto };

  const filas = $derived.by(() => {
    const out: Fila[] = [];
    for (const d of dispositivos.lista) {
      const suyos = proyectos.lista.filter((p) => p.dispositivo === d.id);
      const plegado = dispositivos.plegados.includes(d.id);
      out.push({ id: 'disp-' + d.id, tipo: 'disp', d, cuenta: suyos.length, plegado });
      if (!plegado) for (const p of suyos) out.push({ id: p.id, tipo: 'proy', p });
    }
    return out;
  });

  const activo = $derived(nav.pantalla === 'lienzo' ? nav.abierto : null);
  const iconoTarea: Record<EstadoTarea, NombreIcono> = { corriendo: 'girando', hecha: 'hecho', pendiente: 'reloj', error: 'alerta' };
</script>

<Nav items={filas} {activo} esCabecera={(f) => f.tipo === 'disp'} onelegir={(f) => ir('lienzo', f.id)}>
  {#snippet item(f)}
    {#if f.tipo === 'disp'}
      <button class="disp" aria-expanded={!f.plegado} onclick={() => alternarPlegado(f.d.id)}
        title={f.d.enLinea ? 'En línea' : 'Desconectado'}>
        <Icono nombre={f.d.sistema === 'mac' ? 'portatil' : 'monitor'} />
        <span class="dn">{f.d.nombre}<small>{f.d.detalle}</small></span>
        <i class="punto" class:en-linea={f.d.enLinea} aria-label={f.d.enLinea ? 'en línea' : 'desconectado'}></i>
        <span class="cuenta">{f.cuenta}</span>
        <Icono nombre="sig" clase="plegar" />
      </button>
    {:else}
      <span class="proy">
        <span class="fila1">
          <span class="mini" style:background={f.p.color}>{f.p.iniciales}</span>
          <span class="t">{f.p.nombre}<small>{f.p.subtitulo}</small></span>
          {#if f.p.nuevo}<span class="n nuevo">NUEVO</span>{/if}
        </span>
        {#if f.p.tareas.length}
          <span class="tareas">
            {#each f.p.tareas.slice(0, 2) as t (t.id)}
              <span class="tarea {t.estado}"><Icono nombre={iconoTarea[t.estado]} /><span class="tt">{t.texto}</span><span class="cu">{t.cuando}</span></span>
            {/each}
          </span>
        {/if}
      </span>
    {/if}
  {/snippet}
</Nav>

<style>
  /* Cabecera de dispositivo */
  .disp {
    display: flex; align-items: center; gap: 9px; width: 100%; padding: 7px 9px; border-radius: 11px; text-align: left;
    background: var(--bloque-2); box-shadow: inset 0 0 0 1px var(--line); color: var(--tx); transition: background-color 0.2s;
  }
  .disp:hover { background: var(--line-2); }
  .disp :global(.ic) { width: 16px; height: 16px; color: var(--tx-2); }
  .dn { flex: 1; min-width: 0; font-weight: 600; font-size: 13px; line-height: 1.2; }
  .dn small { display: block; font-weight: 400; font-size: 11.5px; color: var(--tx-3); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .punto { width: 7px; height: 7px; border-radius: 50%; background: var(--tx-3); flex: none; }
  .punto.en-linea { background: var(--lima); box-shadow: 0 0 0 3px rgba(124, 179, 66, 0.2); }
  .cuenta { font: 500 11px var(--mono); color: var(--tx-2); background: var(--bloque); border-radius: 6px; padding: 1px 6px; }
  .disp :global(.plegar) { width: 14px; height: 14px; transform: rotate(90deg); transition: transform 0.3s var(--e-out); }
  .disp[aria-expanded='false'] :global(.plegar) { transform: none; }

  /* Proyecto con sus tareas */
  .proy { display: flex; flex-direction: column; gap: 5px; width: 100%; min-width: 0; padding-left: 4px; }
  .fila1 { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .mini { width: 28px; height: 28px; border-radius: 8px; display: grid; place-items: center; font: 700 12px var(--sans); color: #0b2414; flex: none; }
  .t { display: flex; flex-direction: column; line-height: 1.25; min-width: 0; flex: 1; }
  .t small { color: var(--tx-3); font-size: 12px; }
  .n.nuevo { font: 500 10.5px var(--mono); color: #0b2414; background: var(--lima); border-radius: 6px; padding: 1px 6px; letter-spacing: 0.04em; }
  .tareas { display: flex; flex-direction: column; gap: 3px; padding-left: 38px; }
  .tarea { display: flex; align-items: center; gap: 6px; font-size: 12px; color: var(--tx-2); min-width: 0; }
  .tarea :global(.ic) { width: 13px; height: 13px; flex: none; }
  .tt { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cu { font: 500 11px var(--mono); color: var(--tx-3); flex: none; }
  .tareas .tarea.corriendo :global(.ic) { color: var(--ambar); animation: girar 0.9s linear infinite; }
  .tareas .tarea.hecha :global(.ic) { color: var(--lima); }
  .tareas .tarea.pendiente :global(.ic) { color: var(--azul); }
  .tareas .tarea.error :global(.ic) { color: #d9776f; }
  @keyframes girar { to { transform: rotate(360deg); } }
</style>
