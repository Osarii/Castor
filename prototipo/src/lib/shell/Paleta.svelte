<script lang="ts">
  import { alternarMovimiento, desde } from '$lib/ui/movimiento';
  import Portal from '$lib/ui/Portal.svelte';
  import { buscarEnNavegador } from './estadoInternet.svelte';
  import { comandosEscritorio } from './armazonModelo';
  import { enEscritorio, esMac, leerLocal, interfaz } from './escritorio.svelte';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { leerConversaciones, tituloConversacion } from '$lib/modulos/asistente/conversacionModelo';
  let { ejecutar, registro, habilitadas }: { habilitadas: string[]; ejecutar: (id: string) => void; registro: { id: string; nombre: string; estado: string }[] } = $props();
  import { tick } from 'svelte';
  import { chats, tareasUI, tareasVisibles, proyectos, irSeccion, irProyecto, irTarea, abrirPestanaTarea, cerrarPestanaTarea, cambiarTema, tema, nav, cerrarMenuMovil, historial, avanzar } from '$lib/estado';
  import { siguienteQueNecesita, resumenTarea } from '$lib/estado/tareasModelo';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import IconoEstado from './IconoEstado.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import type { EstadoTarjeta } from '$lib/estado/tareasModelo';

  import { abrirTerminal } from './accionesSeccion';
  import { gruposNavegacion, opcionesGuardables, pestanaRecordada } from './navegacionModelo';
  import { preferenciasNavegacion } from './preferenciasNavegacion.svelte';
  import { terminalesUI } from '$lib/modulos/terminal/estado.svelte';
  import { MAX_TERMINALES, gestoHumano } from '$lib/modulos/terminal/modelo';
  import { proyectosConCarpeta } from '$lib/modulos/terminal/terminalVistaModelo';
  import { borradorBot } from '$lib/modulos/asistente/borradorBot.svelte';

  let resultadosSkill = $state.raw<{ id: string; nombre: string }[]>([]);
  $effect(() => {
    const texto = consulta.trim();
    resultadosSkill = [];
    if (!enEscritorio || !tareasUI.buscarAbierto || texto.length < 2) return;
    let vigente = true;
    const buscar = setTimeout(async () => {
      try {
        const { servicioCatalogo } = await import('$lib/modulos/skills/catalogoServicio');
        if (!vigente) return;
        const resultado = await servicioCatalogo().consultarCatalogo({ texto, tipo: 'skills', limite: 12 });
        if (vigente) resultadosSkill = resultado.items.map(item => ({ id: item.id, nombre: item.name }));
      } catch { /* La búsqueda de secciones y objetos locales sigue disponible. */ }
    }, 180);
    return () => { vigente = false; clearTimeout(buscar); };
  });

  type Opcion = { id: string; grupo: 'Internet' | 'Secciones' | 'Tareas' | 'Proyectos' | 'Comandos'; titulo: string; detalle?: string; alias?: string; icono?: NombreIcono; estado?: EstadoTarjeta; tecla?: string; accion: (evento: MouseEvent | KeyboardEvent) => void };
  const tipos = { Internet: 'Internet', Secciones: 'Sección', Tareas: 'Tarea', Proyectos: 'Proyecto', Comandos: 'Comando' };

  let consulta = $state(''), sel = $state(0), campo = $state<HTMLInputElement>(), lista = $state<HTMLElement>();
  let origen: HTMLElement | null = null;
  const conPuntero = () => tareasUI.origenPaleta !== null;
  const efectoPaleta = { vars: { y: -4, escala: .97, opacidad: 0 }, dur: .16, durSalida: .12, durReducida: .06,
    pivote: () => tareasUI.origenPaleta ?? undefined, habilitado: conPuntero };
  const veloPaleta = { vars: { opacidad: 0 }, dur: .26, durSalida: .16, habilitado: conPuntero };
  let modalTarea = $state(false), modalApp = $state(false);
  const proyectoActivo = $derived(proyectosConCarpeta(proyectos.lista, chats.contextos).find(item => item.proyecto.id === nav.proyecto));
  let entranFilas = false;

  function entradaResultado(nodo: HTMLElement, indice: number) {
    if (!entranFilas || !conPuntero() || indice > 7) return;
    return { destroy: desde(nodo, { y: -4, opacidad: 0 }, { dur: .18, retraso: indice * .035 }).matar };
  }
  const tareas = $derived(tareasVisibles());

  function cerrar() {
    tareasUI.buscarAbierto = false; consulta = ''; sel = 0;
    void tick().then(() => {
      if (document.activeElement === document.body && origen?.getClientRects().length) origen.focus();
    });
  }
  function abrirTarea(id: string, proyecto: string) { abrirPestanaTarea(id); irTarea(proyecto, id, tareasUI.pestanas[id] ?? 'chat'); cerrarMenuMovil(); }
  function cerrarTarea() {
    if (!nav.tarea || !nav.proyecto) return;
    const siguiente = cerrarPestanaTarea(nav.tarea);
    const tarea = tareas.find(t => t.id === siguiente);
    if (tarea) abrirTarea(tarea.id, tarea.proyecto.id);
    else irProyecto(nav.proyecto);
  }
  function terminalActiva(evento: MouseEvent | KeyboardEvent) {
    if (!proyectoActivo || !gestoHumano(evento) || terminalesUI.solicitudes.length >= MAX_TERMINALES) return;
    abrirTerminal({ repo: proyectoActivo.carpeta, proyectoId: proyectoActivo.proyecto.id });
  }

  const norm = (valor: string) => valor.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase('es-CR');
  const comandos = $derived<Opcion[]>([
    ...(historial.adelante ? [{ id: 'c-adelante', grupo: 'Comandos' as const, titulo: 'Adelante en el historial', icono: 'sig' as const, accion: avanzar }] : []),
    ...(nav.tarea ? [{ id: 'c-cerrar-tarea', grupo: 'Comandos' as const, titulo: 'Cerrar tarea actual', icono: 'cerrar' as const, accion: cerrarTarea }] : []),
    { id: 'c-nueva-app', grupo: 'Comandos', titulo: 'Nueva app de escritorio', icono: 'ventanas', accion: () => modalApp = true },
    ...(proyectoActivo && terminalesUI.solicitudes.length < MAX_TERMINALES ? [{ id: 'c-terminal-activa', grupo: 'Comandos' as const, titulo: 'Abrir terminal en el proyecto activo',
      detalle: proyectoActivo.proyecto.nombre, icono: 'codigo' as const, accion: terminalActiva }] : []),
    { id: 'c-navegador', grupo: 'Comandos', titulo: 'Buscar en navegador', icono: 'globo', accion: () => buscarEnNavegador() },
    { id: 'c-tarea', grupo: 'Comandos', titulo: 'Nueva tarea', icono: 'mas', accion: () => (modalTarea = true) },
    { id: 'c-actividad', grupo: 'Comandos', titulo: 'Ver actividad y decisiones pendientes', icono: 'campana', tecla: '⌘⇧A', accion: () => irSeccion('actividad') },
    { id: 'c-tema', grupo: 'Comandos', titulo: tema.actual === 'dark' ? 'Usar tema claro' : 'Usar tema oscuro', icono: tema.actual === 'dark' ? 'sol' : 'luna', accion: () => cambiarTema() },
  ]);
  const opciones = $derived.by<Opcion[]>(() => {
    if (!tareasUI.buscarAbierto) return [];
    const busqueda = consulta.trim();
    const q = norm(busqueda);
    const v = gruposNavegacion.flatMap((grupo): Opcion[] => [
      { id: `g-${grupo.id}`, grupo: 'Secciones', titulo: grupo.titulo, icono: grupo.icono,
        accion: () => irSeccion(grupo.id === 'hoy' || grupo.id === 'bot-quimera' ? grupo.id : grupo.id === 'proyectos' ? 'lista-proyectos' : pestanaRecordada(grupo.id, preferenciasNavegacion.pestanas)) },
      ...opcionesGuardables(grupo).filter(p => p.id !== 'coordinar').map((p): Opcion => ({
        id: `s-${p.id}`, grupo: 'Secciones', titulo: p.titulo, detalle: grupo.titulo, icono: grupo.icono,
        alias: 'alias' in p ? p.alias : undefined, accion: () => irSeccion(p.id),
      })),
    ]);
    const porId = new Map(tareas.map(tarea => [tarea.id, tarea]));
    const recientes = [...tareasUI.abiertas].reverse().flatMap(id => {
      const tarea = porId.get(id);
      porId.delete(id);
      return tarea ? [tarea] : [];
    });
    const t: Opcion[] = [...recientes, ...porId.values()].map(x => ({ id: `t-${x.id}`, grupo: 'Tareas', titulo: x.titulo, detalle: `${x.proyecto.nombre} · ${resumenTarea(x.objetivo, x.estado)}`, estado: x.estado, accion: () => abrirTarea(x.id, x.proyecto.id) }));
    const p: Opcion[] = proyectos.lista.map((x) => ({ id: `p-${x.id}`, grupo: 'Proyectos', titulo: x.nombre, icono: 'maletin', accion: () => irProyecto(x.id) }));
    const registroComandos: Opcion[] = comandosEscritorio.filter(c => {
      if (c.id === 'agregar-proyecto') return enEscritorio;
      if (c.menu === 'Fase') return habilitadas.includes(c.id);
      if (c.id === 'atras') return historial.atras;
      if (c.id === 'siguiente') return !!siguienteQueNecesita(tareas, nav.tarea);
      return !['buscar', 'buscar-vista'].includes(c.id);
    }).map(c => ({
      id: `escritorio-${c.id}`, grupo: 'Comandos', titulo: c.nombre,
      tecla: c.atajo ? c.atajo.replace('CmdOrCtrl+', esMac ? '⌘' : 'Ctrl+').replace('⌘Shift+', '⌘⇧').replace('Enter', '↩') : undefined,
      accion: () => ejecutar(c.id),
    }));
    let chatsGuardados: ReturnType<typeof leerConversaciones> = [];
    try { chatsGuardados = leerConversaciones(leerLocal(`quimera-bot-historial-v1:${authFde.usuario?.id ?? 'local'}`) ?? '[]'); } catch {}
    const objetos: Opcion[] = [
      ...registro.map(a => ({ id: `agente-${a.id}`, titulo: a.nombre, detalle: a.estado, grupo: 'Secciones' as const,
        accion: () => ejecutar(`agente:${a.id}`) })),
      ...chatsGuardados.map(c => ({ id: `conversacion-${c.id}`, titulo: tituloConversacion(c), grupo: 'Secciones' as const,
        accion: () => { interfaz.conversacion = c.id; irSeccion('bot-quimera'); } })),
    ];
    const todas = [...registroComandos, ...v, ...objetos, ...t, ...p, ...comandos];
    if (!q) return [...registroComandos, ...v, ...objetos, ...t.slice(0, 6), ...p.slice(0, 6), ...comandos];
    const preguntar: Opcion = { id: 'c-preguntar', grupo: 'Comandos', titulo: 'Preguntarle a Quimera…', detalle: busqueda, icono: 'chat',
      accion: () => { borradorBot.texto = busqueda.slice(0, 1000); irSeccion('bot-quimera'); } };
    const skills: Opcion[] = resultadosSkill.map(skill => ({
      id: `skill-${skill.id}`, titulo: skill.nombre, detalle: 'Catálogo de Skills', grupo: 'Secciones', icono: 'herramienta',
      accion: () => { interfaz.skill = skill; irSeccion('skills'); },
    }));
    return [...todas.filter(o => norm(`${o.titulo} ${o.detalle ?? ''} ${o.alias ?? ''}`).includes(q)), ...skills, preguntar, { id:'internet-search', grupo:'Internet', titulo:`Buscar en navegador: ${consulta.trim()}`, icono:'globo', accion:() => buscarEnNavegador(busqueda) }];
  });

  function elegir(o: Opcion | undefined, evento: MouseEvent | KeyboardEvent) {
    if (!o) return;
    if (!evento.detail) tareasUI.origenPaleta = null;
    cerrar();
    o.accion(evento);
  }
  async function mover(d: number) {
    if (!opciones.length) return;
    sel = (sel + d + opciones.length) % opciones.length;
    await tick();
    lista?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
  }
  function teclasCampo(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') { e.preventDefault(); void mover(1); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); void mover(-1); }
    else if (e.key === 'Enter') { e.preventDefault(); elegir(opciones[sel], e); }
    else if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); tareasUI.origenPaleta = null; cerrar(); }
  }
  function teclasGlobales(e: KeyboardEvent) {
    if (e.defaultPrevented || e.repeat || document.querySelector('[aria-modal="true"]') && !tareasUI.buscarAbierto) return;
    if ((e.target as HTMLElement)?.closest('input,textarea,select,[contenteditable="true"]')) return;
    const mod = esMac ? e.metaKey : e.ctrlKey;
    if (mod && e.altKey && !e.shiftKey && e.code === 'KeyP') { e.preventDefault(); irSeccion('bot-quimera'); return; }
    if (!mod || e.altKey) return;
    const k = e.key.toLowerCase();
    if (k === 'j' && !e.shiftKey) { e.preventDefault(); tareasUI.origenPaleta = null; tareasUI.buscarAbierto ? cerrar() : (tareasUI.buscarAbierto = true); }
    else if (e.shiftKey && k === 'j') {
      const tarea = siguienteQueNecesita(tareas, nav.tarea);
      if (tarea) { e.preventDefault(); abrirTarea(tarea.id, tarea.proyecto.id); }
    }
    else if (e.shiftKey && k === 'a') { e.preventDefault(); irSeccion('actividad'); }
  }
  $effect.pre(() => {
    if (!tareasUI.buscarAbierto) return;
    entranFilas = true;
    origen = document.activeElement as HTMLElement;
    sel = 0;
    void tick().then(() => { entranFilas = false; campo?.focus(); });
  });
  $effect(() => { void consulta; sel = 0; });
  $effect(() => { if (sel >= opciones.length) sel = Math.max(0, opciones.length - 1); });
</script>

<svelte:window onkeydown={teclasGlobales} />

{#if tareasUI.buscarAbierto}
<Portal>
  <div class="fondo" transition:alternarMovimiento|global={veloPaleta} role="presentation" onclick={(e) => { if (e.target === e.currentTarget) cerrar(); }}>
    <div class="paleta" transition:alternarMovimiento|global={efectoPaleta} role="dialog" tabindex="-1" aria-modal="true" aria-label="Buscar o ejecutar" onkeydown={(e) => { if (e.key === 'Tab') { e.preventDefault(); campo?.focus(); } }}>
      <div class="q"><Icono nombre="buscar" /><input bind:this={campo} bind:value={consulta} onkeydown={teclasCampo} placeholder="Busca secciones, tareas, proyectos o comandos…" aria-label="Buscar o ejecutar" role="combobox" aria-expanded="true" aria-controls="paleta-lista" aria-activedescendant={opciones[sel] ? `op-${opciones[sel].id}` : undefined} /><kbd>Esc</kbd></div>
      <div class="lst" id="paleta-lista" role="listbox" bind:this={lista}>
        {#each opciones as o, i (o.id)}
          <button type="button" id={`op-${o.id}`} class="op" class:act={i === sel} role="option" tabindex="-1"
            aria-selected={i === sel} use:entradaResultado={i} onmousemove={() => (sel = i)} onclick={(evento) => elegir(o, evento)}>
            {#if o.estado}<IconoEstado estado={o.estado} />{:else}<Icono nombre={o.icono ?? 'panel'} />{/if}
            <span class="t"><span>{o.titulo}</span>{#if o.detalle}<small>{o.detalle}</small>{/if}</span>
            {#if o.tecla}<kbd>{o.tecla}</kbd>{/if}
            <span class="tipo">{tipos[o.grupo]}</span>
          </button>
        {:else}
          <p class="nada">Nada coincide con «{consulta}».</p>
        {/each}
      </div>
      <div class="pie"><span><kbd>↑</kbd><kbd>↓</kbd> moverse</span><span><kbd>↩</kbd> abrir</span><span><kbd>⌘K</kbd> cerrar</span></div>
    </div>
  </div>
</Portal>
{/if}

{#if modalApp}<NuevaTarea abierto appEscritorio alCerrar={() => modalApp = false} />{/if}
<NuevaTarea abierto={modalTarea} proyectoInicial={nav.proyecto ?? ''} alCerrar={() => (modalTarea = false)} />

<style>
  .fondo { position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center; padding: min(12vh, 96px) 16px 16px; background: var(--velo-escritorio); }
  .paleta { width: min(620px, 100%); max-height: 64vh; display: flex; flex-direction: column; overflow: hidden; border-radius:12px; background:var(--panel); border:1px solid var(--linea2); box-shadow:var(--shadow-raised); }
  .q { display: flex; align-items: center; gap: 10px; height: 48px; padding: 0 14px; border-bottom: 1px solid var(--linea); color: var(--txt3); }
  .q:has(input:focus-visible) { box-shadow: inset 0 0 0 2px var(--focus-line); }
  .q input { flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; color: var(--txt); font-size: 0.9375rem; user-select: text; }
  .q input::placeholder { color: var(--txt3); }
  .lst { flex: 1; min-height: 0; overflow: auto; padding: 6px; }
  .tipo { font:var(--f-etiqueta) var(--mono); color:var(--txt3); min-width:7ch; text-align:end; }
  .op { display: flex; align-items: center; gap: 10px; width:100%; min-height: 36px; padding: 4px 10px; border-radius: 8px; color: var(--txt); text-align:left; }
  .op.act { background:var(--sel); box-shadow:inset 2px 0 var(--focus-line); }
  .op :global(.ic), .op :global(svg.estado.estado) { width: 16px; height: 16px; color: var(--txt3); flex: none; }
  .op .t { flex: 1; min-width: 0; display: grid; }
  .op .t > span, .op small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .op small { font-size: var(--f-sec); color: var(--txt3); }
  .nada { margin: 0; padding: 18px 12px; color: var(--txt3); text-align: center; }
  .pie { display: flex; gap: 16px; padding: 8px 14px; border-top: 1px solid var(--linea); font-size: var(--f-sec); color: var(--txt3); }
  .pie span { display: inline-flex; align-items: center; gap: 4px; }
</style>
