<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Portal from '$lib/ui/Portal.svelte';
  import { buscarEnNavegador } from './estadoInternet.svelte';
  import { tick } from 'svelte';
  import { tareasUI, tareasVisibles, proyectos, ir, irSeccion, irProyecto, irTarea, abrirPestanaTarea, cambiarTema, tema, nav, cerrarMenuMovil } from '$lib/estado';
  import { siguienteQueNecesita, resumenTarea } from '$lib/estado/tareasModelo';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import IconoEstado from './IconoEstado.svelte';
  import { iniciarRecorrido } from './estadoRecorrido.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
  import { abrirPanel, datosPanel, escritorio, abrirVentanaVacia, aplicaciones, mostrarVentana } from './escritorio.svelte';
  import { filasVentanas, seleccionarVentana } from './paletaVentanas';
  import { olvidarVentanas } from './ventanasModelo';

  type Opcion = { id: string; grupo: 'Internet' | 'Ventanas' | 'Tareas' | 'Proyectos' | 'Comandos'; titulo: string; detalle?: string; icono?: NombreIcono; estado?: EstadoTarjeta; tecla?: string; accion: () => void };

  let consulta = $state(''), sel = $state(0), campo = $state<HTMLInputElement>(), lista = $state<HTMLElement>();
  let origen: HTMLElement | null = null;
  let modalTarea = $state(false), modalProyecto = $state(false);
  const tareas = $derived(tareasVisibles());
  const norm = (t: string) => t.toLocaleLowerCase('es').normalize('NFD').replace(/\p{M}/gu, '');

  function cerrar() { const activa = escritorio.activa; tareasUI.buscarAbierto = false; consulta = ''; sel = 0; queueMicrotask(() => escritorio.activa === activa && origen?.isConnected && origen.focus()); }
  function nuevaVentana() {
    if (abrirVentanaVacia()) void tick().then(() => document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')?.focus());
  }
  function abrirTarea(id: string, proyecto: string) { abrirPestanaTarea(id); irTarea(proyecto, id, tareasUI.pestanas[id] ?? 'chat'); cerrarMenuMovil(); }
  function recuperarVentana(id: string) {
    if (seleccionarVentana(id, escritorio, mostrarVentana)) void tick().then(() => document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')?.focus());
  }

  const comandos = $derived<Opcion[]>([
    { id: 'c-ventana', grupo: 'Comandos', titulo: escritorio.trabajos.length >= 4 ? 'Nueva ventana · Máximo de 4: cierra una' : 'Nueva ventana', icono: 'monitor', tecla: '⌘⌥N / Ctrl+Alt+N', accion: nuevaVentana },
    { id: 'c-tablero', grupo: 'Comandos', titulo: 'Abrir Tablero de fases', icono: 'panel', accion: () => abrirPanel('tablero') },
    { id: 'c-navegador', grupo: 'Comandos', titulo: 'Buscar en navegador', icono: 'globo', accion: () => buscarEnNavegador() },
    { id: 'c-tarea', grupo: 'Comandos', titulo: 'Nueva tarea', icono: 'mas', tecla: '⌘N', accion: () => (modalTarea = true) },
    { id: 'c-proyecto', grupo: 'Comandos', titulo: 'Nuevo proyecto', icono: 'maletin', accion: () => (modalProyecto = true) },
    { id: 'c-siguiente', grupo: 'Comandos', titulo: 'Ir a la siguiente que me necesita', icono: 'campana', tecla: '⌘⇧J', accion: () => { const t = siguienteQueNecesita(tareas, nav.tarea); if (t) abrirTarea(t.id, t.proyecto.id); } },
    { id: 'c-trabajo', grupo: 'Comandos', titulo: 'Ir a Trabajo', icono: 'maletin', accion: () => irSeccion('proyectos') },
    { id: 'c-reuniones', grupo: 'Comandos', titulo: 'Ir a Reuniones', icono: 'video', accion: () => ir('reuniones') },
    { id: 'c-reportes', grupo: 'Comandos', titulo: 'Ir a Reportes', icono: 'chat', accion: () => ir('escucha') },
    { id: 'c-biblioteca', grupo: 'Comandos', titulo: 'Ir a Biblioteca', icono: 'libro', accion: () => irSeccion('biblioteca') },
    { id: 'c-cuentas', grupo: 'Comandos', titulo: 'Ajustes: Cuentas de Codex', icono: 'ajustes', accion: () => irSeccion('ajustes') },
    { id: 'c-actividad', grupo: 'Comandos', titulo: 'Ver actividad y decisiones pendientes', icono: 'campana', tecla: '⌘⇧A', accion: () => abrirPanel('actividad') },
    { id: 'c-consumo', grupo: 'Comandos', titulo: 'Ver consumo medido', icono: 'onda', accion: () => abrirPanel('consumo') },
    { id: 'c-notas', grupo: 'Comandos', titulo: 'Abrir notas rápidas', icono: 'libro', tecla: '⌘⇧N', accion: () => abrirPanel('notas') },
    { id: 'c-organizar', grupo: 'Comandos', titulo: 'Organizar ventanas', icono: 'panel', accion: () => { olvidarVentanas(); escritorio.organizar++; } },
    { id: 'c-recorrido', grupo: 'Comandos', titulo: 'Ver el recorrido de la app', icono: 'play', accion: () => iniciarRecorrido() },
    { id: 'c-tema', grupo: 'Comandos', titulo: tema.actual === 'dark' ? 'Usar tema claro' : 'Usar tema oscuro', icono: tema.actual === 'dark' ? 'sol' : 'luna', accion: () => cambiarTema() },
  ]);
  const opciones = $derived.by<Opcion[]>(() => {
    if (!tareasUI.buscarAbierto) return [];
    const busqueda = consulta.trim();
    const q = norm(busqueda);
    const v: Opcion[] = filasVentanas(escritorio, escritorio.paneles.map(p => ({ ...datosPanel(p.id), id: p.id })), proyectos.lista, tareasUI.objetivos, busqueda).map(x => ({ ...x, id: `v-${x.id}`, grupo: 'Ventanas', accion: () => recuperarVentana(x.id) }));
    const t: Opcion[] = tareas.map((x) => ({ id: `t-${x.id}`, grupo: 'Tareas', titulo: x.titulo, detalle: `${x.proyecto.nombre} · ${resumenTarea(x.objetivo, x.estado)}`, estado: x.estado, accion: () => abrirTarea(x.id, x.proyecto.id) }));
    const p: Opcion[] = proyectos.lista.map((x) => ({ id: `p-${x.id}`, grupo: 'Proyectos', titulo: x.nombre, icono: 'maletin', accion: () => irProyecto(x.id) }));
    const todas = [...t, ...p, ...comandos];
    if (!q) return [...v, ...t.slice(0, 6), ...comandos];
    return [{ id:'internet-search', grupo:'Internet', titulo:`Buscar en navegador: ${consulta.trim()}`, icono:'globo', accion:() => buscarEnNavegador(busqueda) }, ...v, ...todas.filter((o) => norm(`${o.titulo} ${o.detalle ?? ''}`).includes(q))];
  });
  const grupos = $derived(['Internet', 'Ventanas', 'Tareas', 'Proyectos', 'Comandos'].map((g) => ({ g, items: opciones.filter((o) => o.grupo === g) })).filter((x) => x.items.length));

  function elegir(o: Opcion | undefined) { if (!o) return; cerrar(); o.accion(); }
  async function mover(d: number) {
    if (!opciones.length) return;
    sel = (sel + d + opciones.length) % opciones.length;
    await tick();
    lista?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
  }
  function teclasCampo(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') { e.preventDefault(); void mover(1); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); void mover(-1); }
    else if (e.key === 'Enter') { e.preventDefault(); elegir(opciones[sel]); }
    else if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); cerrar(); }
  }
  function teclasGlobales(e: KeyboardEvent) {
    if (e.defaultPrevented || e.repeat || document.querySelector('[aria-modal="true"]') && !tareasUI.buscarAbierto) return;
    const mod = e.metaKey || e.ctrlKey;
    if (mod && e.altKey && !e.shiftKey && e.code === 'KeyN') { e.preventDefault(); if (tareasUI.buscarAbierto) cerrar(); nuevaVentana(); return; }
    if (!mod || e.altKey) return;
    const k = e.key.toLowerCase();
    if ((k === 'k' || k === 'j') && !e.shiftKey) { e.preventDefault(); tareasUI.buscarAbierto ? cerrar() : (tareasUI.buscarAbierto = true); }
    else if (k === 'n' && !e.shiftKey && proyectos.lista.length) { e.preventDefault(); modalTarea = true; }
    else if (e.shiftKey && k === 'a') { e.preventDefault(); abrirPanel('actividad'); }
    else if (e.shiftKey && k === 'n') { e.preventDefault(); abrirPanel('notas'); }
  }
  $effect(() => { if (tareasUI.buscarAbierto) { origen = document.activeElement as HTMLElement; sel = 0; queueMicrotask(() => campo?.focus()); } });
  $effect(() => { void consulta; sel = 0; });
  $effect(() => { if (sel >= opciones.length) sel = Math.max(0, opciones.length - 1); });
</script>

<svelte:window onkeydown={teclasGlobales} />

{#if tareasUI.buscarAbierto}
<Portal>
  <div transition:suave|global class="fondo" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) cerrar(); }}>
    <div transition:suave|global class="paleta" role="dialog" tabindex="-1" aria-modal="true" aria-label="Buscar o ejecutar" onkeydown={(e) => { if (e.key === 'Tab') { e.preventDefault(); campo?.focus(); } }}>
      <div class="q"><Icono nombre="buscar" /><input bind:this={campo} bind:value={consulta} onkeydown={teclasCampo} placeholder="Busca ventanas, tareas, proyectos o comandos…" aria-label="Buscar o ejecutar" aria-controls="paleta-lista" aria-activedescendant={opciones[sel] ? `op-${opciones[sel].id}` : undefined} /><kbd>Esc</kbd></div>
      <div class="lst" id="paleta-lista" role="listbox" bind:this={lista}>
        {#each grupos as { g, items } (g)}
          <div class="gr lbl">{g}</div>
          {#each items as o (o.id)}
            {@const i = opciones.indexOf(o)}
            <button type="button" id={`op-${o.id}`} class="op" class:act={i === sel} role="option" tabindex="-1" aria-selected={i === sel} onmousemove={() => (sel = i)} onclick={() => elegir(o)}>
              {#if o.estado}<IconoEstado estado={o.estado} />{:else if o.icono}<Icono nombre={o.icono} />{/if}
              <span class="t"><span>{o.titulo}</span>{#if o.detalle}<small>{o.detalle}</small>{/if}</span>
              {#if o.tecla}<kbd>{o.tecla}</kbd>{/if}
            </button>
          {/each}
        {:else}
          <p class="nada">Nada coincide con «{consulta}».</p>
        {/each}
      </div>
      <div class="pie"><span><kbd>↑</kbd><kbd>↓</kbd> moverse</span><span><kbd>↩</kbd> abrir</span><span><kbd>⌘K</kbd> cerrar</span></div>
    </div>
  </div>
</Portal>
{/if}

<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => (modalProyecto = false)} />
<NuevaTarea abierto={modalTarea} proyectoInicial={nav.proyecto ?? ''} alCerrar={() => (modalTarea = false)} />

<style>
  .fondo { position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center; padding: 14vh 16px 16px; background: rgba(0, 0, 0, .45); backdrop-filter:none; animation:none; }
  .paleta { width: min(600px, 100%); max-height: 64vh; display: flex; flex-direction: column; overflow: hidden; border-radius: 14px; background: var(--panel); border: 1px solid var(--linea2); box-shadow: 0 24px 64px -16px rgba(0, 0, 0, .55), 0 1px 0 var(--resalte) inset; animation:none; }
  .q { display: flex; align-items: center; gap: 10px; height: 48px; padding: 0 14px; border-bottom: 1px solid var(--linea); color: var(--txt3); }
  .q:focus-within { box-shadow: inset 0 0 0 2px var(--focus-line); }
  .q input { flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; color: var(--txt); font-size: 0.9375rem; user-select: text; }
  .q input::placeholder { color: var(--txt3); }
  .lst { flex: 1; min-height: 0; overflow: auto; padding: 6px; }
  .gr { padding: 8px 10px 4px; }
  .op { display: flex; align-items: center; gap: 10px; width:100%; min-height: 36px; padding: 4px 10px; border-radius: 8px; color: var(--txt); text-align:left; }
  .op.act { background: var(--hover); box-shadow: 0 0 0 1px var(--linea2) inset; }
  .op :global(.ic), .op :global(svg.estado) { width: 16px; height: 16px; color: var(--txt3); flex: none; }
  .op .t { flex: 1; min-width: 0; display: grid; }
  .op .t > span, .op small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .op small { font-size: var(--f-sec); color: var(--txt3); }
  .nada { margin: 0; padding: 18px 12px; color: var(--txt3); text-align: center; }
  .pie { display: flex; gap: 16px; padding: 8px 14px; border-top: 1px solid var(--linea); font-size: var(--f-sec); color: var(--txt3); }
  .pie span { display: inline-flex; align-items: center; gap: 4px; }
  @keyframes fundido { from { opacity: 0; } }
  @keyframes emerger { from { opacity: 0; transform: translateY(-6px) scale(.98); } }
</style>
