<script lang="ts">
  import { a as llevarA, alternarMovimiento, cancelar, desde, desplazarHacia, scrollSuave } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import { agruparPorSeccion, iconoComando, seccionMenu, teclasAtajo, type SeccionPaleta } from './paletaModelo';
  import Portal from '$lib/ui/Portal.svelte';
  import { buscarEnNavegador } from './estadoInternet.svelte';
  import { comandosEscritorio } from './armazonModelo';
  import { enEscritorio, esMac, leerLocal, interfaz } from './escritorio.svelte';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { leerConversaciones, tituloConversacion } from '$lib/modulos/asistente/conversacionModelo';
  let { ejecutar = () => {}, registro = [], habilitadas = [] }: { habilitadas?: string[]; ejecutar?: (id: string) => void; registro?: { id: string; nombre: string; estado: string }[] } = $props();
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
  let buscandoSkills = $state(false);
  $effect(() => {
    const texto = consulta.trim();
    resultadosSkill = [];
    buscandoSkills = false;
    if (!enEscritorio || !tareasUI.buscarAbierto || texto.length < 2) return;
    let vigente = true;
    buscandoSkills = true;
    const buscar = setTimeout(async () => {
      try {
        const { servicioCatalogo } = await import('$lib/modulos/skills/catalogoServicio');
        if (!vigente) return;
        const resultado = await servicioCatalogo().consultarCatalogo({ texto, tipo: 'skills', limite: 12 });
        if (vigente) resultadosSkill = resultado.items.map(item => ({ id: item.id, nombre: item.name }));
      } catch { /* La búsqueda de secciones y objetos locales sigue disponible. */ }
      if (vigente) buscandoSkills = false;
    }, 180);
    return () => { vigente = false; clearTimeout(buscar); };
  });

  type Opcion = { id: string; grupo: 'Internet' | 'Secciones' | 'Tareas' | 'Proyectos' | 'Comandos'; seccion?: SeccionPaleta; titulo: string; detalle?: string; alias?: string; icono?: NombreIcono; estado?: EstadoTarjeta; tecla?: string; accion: (evento: MouseEvent | KeyboardEvent) => void };
  const seccionGrupo: Record<Opcion['grupo'], SeccionPaleta> = { Internet: 'Más', Secciones: 'Ir a', Tareas: 'Tareas', Proyectos: 'Proyectos', Comandos: 'Acciones' };
  const seccionDe = (o: Opcion) => o.seccion ?? seccionGrupo[o.grupo];

  let consulta = $state(''), sel = $state(0), campo = $state<HTMLInputElement>(), lista = $state<HTMLElement>();
  let origen: HTMLElement | null = null;
  // Abre igual con teclado o con puntero: el buscador recibe el foco desde el primer cuadro.
  const efectoPaleta = { vars: { y: -10, escala: .965, opacidad: 0 }, dur: .3, durSalida: .16, curva: 'expo.out' as const,
    pivote: () => tareasUI.origenPaleta ?? undefined };
  const veloPaleta = { vars: { opacidad: 0 }, dur: .3, durSalida: .16 };
  let modalTarea = $state(false), modalApp = $state(false);
  const proyectoActivo = $derived(proyectosConCarpeta(proyectos.lista, chats.contextos).find(item => item.proyecto.id === nav.proyecto));
  let entranFilas = false;

  function entradaResultado(nodo: HTMLElement, indice: number) {
    if (!entranFilas || indice > 9) return;
    return { destroy: desde(nodo, { y: 6, opacidad: 0 }, { dur: .32, curva: 'expo.out', retraso: .05 + indice * .028 }).matar };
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
    { id: 'c-nueva-app', grupo: 'Comandos', titulo: 'Nueva app', icono: 'ventanas', accion: () => modalApp = true },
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
      id: `escritorio-${c.id}`, grupo: 'Comandos', seccion: seccionMenu(c.menu), titulo: c.nombre, icono: iconoComando(c.id),
      tecla: c.atajo || undefined,
      accion: () => ejecutar(c.id),
    }));
    let chatsGuardados: ReturnType<typeof leerConversaciones> = [];
    try { chatsGuardados = leerConversaciones(leerLocal(`quimera-bot-historial-v1:${authFde.usuario?.id ?? 'local'}`) ?? '[]'); } catch {}
    const objetos: Opcion[] = [
      ...registro.map(a => ({ id: `agente-${a.id}`, titulo: a.nombre, detalle: a.estado, grupo: 'Secciones' as const, seccion: 'Agentes' as const, icono: 'agente' as const,
        accion: () => ejecutar(`agente:${a.id}`) })),
      ...chatsGuardados.slice(0, 8).map(c => ({ id: `conversacion-${c.id}`, titulo: tituloConversacion(c), grupo: 'Secciones' as const, seccion: 'Conversaciones' as const, icono: 'chat' as const,
        accion: () => { interfaz.conversacion = c.id; irSeccion('bot-quimera'); } })),
    ];
    const todas = [...registroComandos, ...v, ...objetos, ...t, ...p, ...comandos];
    if (!q) return agruparPorSeccion([...registroComandos, ...v, ...objetos, ...t.slice(0, 6), ...p.slice(0, 6), ...comandos].map(o => ({ ...o, seccion: seccionDe(o) })));
    const preguntar: Opcion = { id: 'c-preguntar', grupo: 'Comandos', seccion: 'Más', titulo: 'Preguntarle a Quimera…', detalle: busqueda, icono: 'chat',
      accion: () => { borradorBot.texto = busqueda.slice(0, 1000); irSeccion('bot-quimera'); } };
    const skills: Opcion[] = resultadosSkill.map(skill => ({
      id: `skill-${skill.id}`, titulo: skill.nombre, detalle: 'Catálogo de Skills', grupo: 'Secciones', seccion: 'Skills', icono: 'herramienta',
      accion: () => { interfaz.skill = skill; irSeccion('skills'); },
    }));
    const internet: Opcion = { id:'internet-search', grupo:'Internet', titulo:`Buscar en navegador: ${busqueda}`, icono:'globo', accion:() => buscarEnNavegador(busqueda) };
    return agruparPorSeccion([...todas.filter(o => norm(`${o.titulo} ${o.detalle ?? ''} ${o.alias ?? ''}`).includes(q)), ...skills, preguntar, internet]
      .map(o => ({ ...o, seccion: seccionDe(o) })));
  });

  function elegir(o: Opcion | undefined, evento: MouseEvent | KeyboardEvent) {
    if (!o) return;
    if (!evento.detail) tareasUI.origenPaleta = null;
    cerrar();
    o.accion(evento);
  }
  async function mover(d: number) {
    if (!opciones.length) return;
    deslizar = 'teclado';
    sel = (sel + d + opciones.length) % opciones.length;
    await tick();
    desplazarHacia(lista?.querySelector<HTMLElement>('[aria-selected="true"]'), { bloque: 'nearest', margen: 28, dur: .2 });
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

  // Resaltado único que se desliza entre filas. Al escribir o al abrir se coloca sin movimiento.
  let foco = $state<HTMLElement>(), deslizar: 'teclado' | 'puntero' | null = null, focoListo = false;
  function apuntar(i: number) { if (i !== sel) { deslizar = 'puntero'; sel = i; } }
  $effect(() => {
    const fila = opciones[sel] && lista?.querySelector<HTMLElement>(`[id="op-${CSS.escape(opciones[sel].id)}"]`);
    const modo = deslizar; deslizar = null;
    if (!foco) return;
    if (!fila) { foco.style.opacity = '0'; focoListo = false; return; }
    foco.style.height = `${fila.offsetHeight}px`;
    if (!modo || !focoListo || movimientoReducido()) {
      cancelar(foco);
      foco.style.transform = `translateY(${fila.offsetTop}px)`;
      foco.style.opacity = '1';
      focoListo = true;
      return;
    }
    llevarA(foco, { y: fila.offsetTop }, { dur: modo === 'teclado' ? .16 : .24, curva: 'seleccion' });
  });
  $effect(() => { if (!tareasUI.buscarAbierto) focoListo = false; });
  const estadoOrbe = $derived(buscandoSkills ? 'herramienta' : consulta.trim() && opciones.length <= 2 ? 'esperando' : consulta.trim() ? 'escuchando' : 'reposo');
  $effect(() => { if (sel >= opciones.length) sel = Math.max(0, opciones.length - 1); });
</script>

<svelte:window onkeydown={teclasGlobales} />

{#if tareasUI.buscarAbierto}
<Portal>
  <div class="fondo" transition:alternarMovimiento|global={veloPaleta} role="presentation" onclick={(e) => { if (e.target === e.currentTarget) cerrar(); }}>
    <div class="paleta" transition:alternarMovimiento|global={efectoPaleta} role="dialog" tabindex="-1" aria-modal="true" aria-label="Buscar o ejecutar" onkeydown={(e) => { if (e.key === 'Tab') { e.preventDefault(); campo?.focus(); } }}>
      <div class="q">
        <span class="orbe-q"><Orbe estado={estadoOrbe} tamano={22} decorativo /></span>
        <input bind:this={campo} bind:value={consulta} onkeydown={teclasCampo} placeholder="Busca secciones, tareas, proyectos o comandos…" aria-label="Buscar o ejecutar" role="combobox" aria-expanded="true" aria-controls="paleta-lista" aria-activedescendant={opciones[sel] ? `op-${opciones[sel].id}` : undefined} />
        <kbd class="tecla">Esc</kbd>
      </div>
      <div class="lst" id="paleta-lista" role="listbox" bind:this={lista} use:scrollSuave>
        <div class="filas">
          <span class="foco" bind:this={foco} aria-hidden="true"></span>
          {#each opciones as o, i (o.id)}
            {#if i === 0 || opciones[i - 1].seccion !== o.seccion}<div class="seccion" role="presentation">{o.seccion}</div>{/if}
            <button type="button" id={`op-${o.id}`} class="op" class:act={i === sel} role="option" tabindex="-1"
              aria-selected={i === sel} use:entradaResultado={i} onmousemove={() => apuntar(i)} onclick={(evento) => elegir(o, evento)}>
              <span class="ico">{#if o.estado}<IconoEstado estado={o.estado} />{:else}<Icono nombre={o.icono ?? 'panel'} />{/if}</span>
              <span class="titulo">{o.titulo}</span>
              {#if o.detalle}<small>{o.detalle}</small>{/if}
              {#if o.tecla}<span class="atajo" aria-label={`Atajo ${o.tecla}`}>{#each teclasAtajo(o.tecla, esMac) as tecla, n (n)}<kbd class="tecla">{tecla}</kbd>{/each}</span>{/if}
            </button>
          {:else}
            <div class="nada"><Orbe estado="esperando" tamano={32} decorativo /><p>Nada coincide con «{consulta}».</p></div>
          {/each}
        </div>
      </div>
      <div class="pie"><span><kbd class="tecla">↑</kbd><kbd class="tecla">↓</kbd> moverse</span><span><kbd class="tecla">↩</kbd> abrir</span><span class="der"><kbd class="tecla">{esMac ? '⌘' : 'Ctrl'}</kbd><kbd class="tecla">K</kbd> cerrar</span></div>
    </div>
  </div>
</Portal>
{/if}

{#if modalApp}<NuevaTarea abierto appEscritorio alCerrar={() => modalApp = false} />{/if}
<NuevaTarea abierto={modalTarea} proyectoInicial={nav.proyecto ?? ''} alCerrar={() => (modalTarea = false)} />

<style>
  .fondo { position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center; padding: min(13vh, 108px) 16px 16px; background: var(--velo-escritorio); }
  .paleta { position: relative; isolation: isolate; width: min(640px, 100%); max-height: 66vh; display: flex; flex-direction: column; overflow: hidden;
    border-radius: 16px; background: var(--panel); border: 1px solid color-mix(in srgb, var(--linea2) 55%, transparent); box-shadow: var(--shadow-raised); }
  /* Halo de orbe: luz cálida que nace detrás del buscador. */
  .paleta::before { content: ''; position: absolute; z-index: -1; inset: -120px auto auto -90px; width: 360px; height: 260px; pointer-events: none;
    background: radial-gradient(closest-side, color-mix(in srgb, var(--pri) 13%, transparent), transparent); }
  .q { display: flex; align-items: center; gap: 12px; height: 56px; padding: 0 16px; border-bottom: 1px solid var(--linea); }
  .q:has(input:focus-visible) { border-bottom-color: color-mix(in srgb, var(--pri) 45%, var(--linea)); }
  .orbe-q { display: grid; place-items: center; inline-size: 26px; block-size: 26px; flex: none; }
  .q input { flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; color: var(--txt); font-size: 1rem; user-select: text; }
  .q input::placeholder { color: var(--txt3); }
  .lst { flex: 1; min-height: 0; overflow: auto; padding: 4px 8px 8px; scroll-padding: 28px 0 8px; }
  .filas { position: relative; display: block; }
  .foco { position: absolute; inset: 0 0 auto; z-index: 0; height: 40px; border-radius: 10px; opacity: 0; pointer-events: none;
    background: radial-gradient(120px 60px at 18px 50%, color-mix(in srgb, var(--pri) 20%, transparent), transparent 70%), var(--sel);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--pri) 18%, transparent); }
  .seccion { padding: 12px 12px 4px; font-size: var(--f-sec); font-weight: 600; color: var(--txt3); letter-spacing: .01em; }
  .op { position: relative; z-index: 1; display: flex; align-items: center; gap: 12px; width: 100%; height: 40px; padding: 0 12px; border-radius: 10px;
    background: transparent; color: var(--txt2); text-align: left; }
  .op.act { color: var(--txt); }
  .ico { display: grid; place-items: center; inline-size: 18px; flex: none; color: var(--txt3); }
  .op.act .ico { color: var(--pri-t); }
  .ico :global(.ic), .ico :global(svg.estado.estado) { width: 16px; height: 16px; }
  .titulo { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .op small { flex: 1 1 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--f-sec); color: var(--txt3); }
  .op:not(:has(small)) .titulo { flex: 1 1 auto; }
  .atajo { display: inline-flex; gap: 3px; flex: none; margin-inline-start: auto; }
  .tecla { display: inline-grid; place-items: center; min-width: 20px; height: 20px; padding: 0 5px; border-radius: 6px; font: 500 11px/1 var(--sans, inherit);
    color: var(--txt3); background: color-mix(in srgb, var(--txt) 5%, transparent); border: 1px solid color-mix(in srgb, var(--linea2) 45%, transparent); box-shadow: none; }
  .op.act .tecla { color: var(--txt2); }
  .nada { display: grid; justify-items: center; gap: 8px; padding: 28px 12px 22px; color: var(--txt3); text-align: center; }
  .nada p { margin: 0; }
  .pie { display: flex; gap: 16px; padding: 9px 16px; border-top: 1px solid var(--linea); font-size: var(--f-sec); color: var(--txt3); }
  .pie span { display: inline-flex; align-items: center; gap: 4px; }
  .pie .der { margin-inline-start: auto; }
</style>
