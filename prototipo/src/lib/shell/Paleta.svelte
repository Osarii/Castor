<script lang="ts">
  import { a as llevarA, alternarMovimiento, cancelar, desde, desplazarHacia, scrollSuave } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { buscarPaleta, destinoComando, destinosUnicos, iconoComando, seccionMenu, sugerenciasPaleta, teclasAtajo,
    type EntradaPaleta, type ResultadosPaleta } from './paletaModelo';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { siguienteFila } from '$lib/ui/listaEscritorioModelo';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { ladosDeTareas, type TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';
  import Portal from '$lib/ui/Portal.svelte';
  import { buscarEnNavegador } from './estadoInternet.svelte';
  import { comandosEscritorio } from './armazonModelo';
  import { enEscritorio, esMac, guardarLocal, leerLocal, interfaz } from './escritorio.svelte';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { leerConversaciones, tituloConversacion } from '$lib/modulos/asistente/conversacionModelo';
  let { ejecutar = () => {}, registro = [], habilitadas = [] }: { habilitadas?: string[]; ejecutar?: (id: string) => void; registro?: { id: string; nombre: string; estado: string }[] } = $props();
  import { tick, untrack } from 'svelte';
  import { chats, tareasUI, tareasVisibles, proyectos, irSeccion, irProyecto, irTarea, abrirPestanaTarea, cerrarPestanaTarea, cambiarTema, tema, nav, cerrarMenuMovil, historial, avanzar } from '$lib/estado';
  import { siguienteQueNecesita, resumenTarea } from '$lib/estado/tareasModelo';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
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

  type Opcion = EntradaPaleta & {
    icono?: NombreIcono; estado?: EstadoTarjeta; lados?: TonoLado[];
    accion: (evento: MouseEvent | KeyboardEvent) => void;
  };

  const iconoEstado: Record<EstadoTarjeta, NombreIcono> = {
    necesita: 'campana', trabajando: 'agente', hecha: 'hecho', error: 'alerta', dormida: 'pausa',
  };

  let consulta = $state(''), idElegido = $state<string>(), campo = $state<HTMLInputElement>(), lista = $state<HTMLElement>();
  let dialogo = $state<HTMLElement>();
  let origen: HTMLElement | null = null;
  let foco = $state<HTMLElement>(), deslizar: 'teclado' | 'puntero' | null = null, focoListo = false;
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

  function cerrar() { tareasUI.buscarAbierto = false; }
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

  const claveRecientes = $derived(`quimera:buscador-recientes:${authFde.usuario?.id ?? 'local'}`);
  let recientes = $state.raw<string[]>([]);
  $effect(() => {
    const clave = claveRecientes;
    const proyecto = nav.proyecto;
    const tarea = nav.tarea;
    let guardados: string[] = [];
    try {
      const datos: unknown = JSON.parse(leerLocal(clave) ?? '[]');
      if (Array.isArray(datos)) guardados = datos.filter(id => typeof id === 'string');
    } catch { /* Sigue disponible sin historial guardado. */ }
    const visitados = [...(tarea ? [`t-${tarea}`] : []), ...(proyecto ? [`p-${proyecto}`] : [])];
    const nuevos = [...new Set([...visitados, ...guardados])].slice(0, 30);
    recientes = nuevos;
    if (visitados.length) guardarLocal(clave, JSON.stringify(nuevos));
  });

  const comandos = $derived<Opcion[]>([
    ...(historial.adelante ? [{ id: 'c-adelante', seccion: 'Acciones' as const, titulo: 'Adelante en el historial', icono: 'sig' as const, accion: avanzar }] : []),
    ...(nav.tarea ? [{ id: 'c-cerrar-tarea', seccion: 'Esta fase' as const, titulo: 'Cerrar tarea actual', icono: 'cerrar' as const, accion: cerrarTarea }] : []),
    { id: 'c-nueva-app', seccion: 'Acciones', titulo: 'Nueva app', icono: 'ventanas', accion: () => modalApp = true },
    ...(proyectoActivo && terminalesUI.solicitudes.length < MAX_TERMINALES ? [{ id: 'c-terminal-activa', seccion: 'Acciones' as const, titulo: 'Abrir terminal en el proyecto activo',
      detalle: proyectoActivo.proyecto.nombre, icono: 'codigo' as const, accion: terminalActiva }] : []),
    { id: 'c-navegador', destino: 'navegador', seccion: 'Ir a', titulo: 'Buscar en navegador', icono: 'globo', accion: () => buscarEnNavegador() },
    { id: 'c-tarea', seccion: 'Acciones', titulo: 'Nueva tarea', icono: 'mas', accion: () => (modalTarea = true) },
    { id: 'c-actividad', destino: 'actividad', seccion: 'Ir a', titulo: 'Ver actividad y decisiones pendientes', icono: 'campana', tecla: 'CmdOrCtrl+Shift+A', accion: () => irSeccion('actividad') },
    { id: 'c-tema', seccion: 'Ver', titulo: tema.actual === 'dark' ? 'Usar tema claro' : 'Usar tema oscuro', icono: tema.actual === 'dark' ? 'sol' : 'luna', accion: () => cambiarTema() },
  ]);
  const registroComandos = $derived(comandosEscritorio.filter(c => {
    if (c.id === 'agregar-proyecto') return enEscritorio;
    if (c.menu === 'Fase') return habilitadas.includes(c.id);
    if (c.id === 'atras') return historial.atras;
    if (c.id === 'siguiente') return !!siguienteQueNecesita(tareas, nav.tarea);
    return !['buscar', 'buscar-vista'].includes(c.id);
  }).map((c): Opcion => ({
    id: `escritorio-${c.id}`, destino: destinoComando(c.id), seccion: seccionMenu(c.menu), titulo: c.nombre,
    icono: iconoComando(c.id), tecla: c.atajo || undefined, accion: () => ejecutar(c.id),
  })));

  const secciones = $derived.by(() => {
    const grupos: Opcion[] = [];
    const vistas: Opcion[] = [];
    for (const grupo of gruposNavegacion) {
      const principal = grupo.id === 'hoy' || grupo.id === 'bot-quimera' || grupo.id === 'proyectos';
      const destino = grupo.id === 'proyectos' ? 'lista-proyectos'
        : grupo.id === 'hoy' || grupo.id === 'bot-quimera' ? grupo.id
        : pestanaRecordada(grupo.id, preferenciasNavegacion.pestanas);
      (principal ? vistas : grupos).push({
        id: `g-${grupo.id}`, destino, seccion: 'Ir a', titulo: grupo.titulo, icono: grupo.icono, accion: () => irSeccion(destino),
      });
      for (const p of opcionesGuardables(grupo)) {
        if (p.id === 'coordinar') continue;
        vistas.push({
          id: `s-${p.id}`, destino: p.id, seccion: 'Ir a', titulo: p.titulo, icono: p.icono ?? grupo.icono,
          detalle: p.titulo === grupo.titulo ? undefined : grupo.titulo, alias: p.alias ? [p.alias] : undefined,
          accion: () => irSeccion(p.id),
        });
      }
    }
    const ejecutables = new Map([...registroComandos, ...comandos].filter(o => o.destino).map(o => [o.destino, o.accion]));
    return destinosUnicos([...vistas, ...grupos, ...registroComandos, ...comandos]).map(o => ({
      ...o, accion: ejecutables.get(o.destino) ?? o.accion,
    }));
  });

  const opcionesTarea = $derived(tareas.map((x): Opcion => ({
    id: `t-${x.id}`, seccion: 'Tareas', titulo: x.titulo, detalle: `${x.proyecto.nombre} · ${resumenTarea(x.objetivo, x.estado)}`,
    estado: x.estado, accion: () => abrirTarea(x.id, x.proyecto.id),
  })));

  const opcionesProyecto = $derived.by(() => {
    const porProyecto = new Map<string, (typeof tareas)[number][]>();
    for (const tarea of tareas) {
      const delProyecto = porProyecto.get(tarea.proyecto.id);
      if (delProyecto) delProyecto.push(tarea);
      else porProyecto.set(tarea.proyecto.id, [tarea]);
    }
    return proyectos.lista.map((x): Opcion => ({
      id: `p-${x.id}`, seccion: 'Proyectos', titulo: x.nombre, icono: 'maletin', detalle: 'Proyecto',
      lados: ladosDeTareas(porProyecto.get(x.id) ?? []), accion: () => irProyecto(x.id),
    }));
  });

  const alternativas = $derived.by<Opcion[]>(() => {
    const texto = consulta.trim();
    return [
      { id: 'internet-search', seccion: 'Más', titulo: 'Buscar en internet', detalle: `Buscar en navegador: ${texto}`, icono: 'globo',
        accion: () => buscarEnNavegador(texto) },
      { id: 'c-preguntar', seccion: 'Más', titulo: 'Preguntarle a Quimera', icono: 'chat',
        accion: () => { borradorBot.texto = texto.slice(0, 1000); irSeccion('bot-quimera'); } },
    ];
  });

  const coincidencias = $derived.by<ResultadosPaleta<Opcion>>(() => {
    if (!tareasUI.buscarAbierto || !consulta.trim()) return [];
    let guardadas: ReturnType<typeof leerConversaciones> = [];
    try { guardadas = leerConversaciones(leerLocal(`quimera-bot-historial-v1:${authFde.usuario?.id ?? 'local'}`) ?? '[]'); }
    catch { /* Los demás resultados siguen disponibles. */ }
    const objetos: Opcion[] = [
      ...registro.map((a): Opcion => ({ id: `agente-${a.id}`, titulo: a.nombre, detalle: a.estado, seccion: 'Agentes', icono: 'agente',
        accion: () => ejecutar(`agente:${a.id}`) })),
      ...guardadas.slice(0, 8).map((c): Opcion => ({ id: `conversacion-${c.id}`, titulo: tituloConversacion(c), seccion: 'Conversaciones', icono: 'chat',
        accion: () => { interfaz.conversacion = c.id; irSeccion('bot-quimera'); } })),
    ];
    const skills = resultadosSkill.map((skill): Opcion => ({
      id: `skill-${skill.id}`, titulo: skill.nombre, detalle: 'Catálogo de Skills', seccion: 'Skills', icono: 'herramienta',
      accion: () => { interfaz.skill = skill; irSeccion('skills'); },
    }));
    return buscarPaleta([...secciones, ...opcionesTarea, ...opcionesProyecto, ...objetos], consulta, skills);
  });

  const grupos = $derived.by<ResultadosPaleta<Opcion>>(() => {
    if (!tareasUI.buscarAbierto) return [];
    if (consulta.trim()) return [...coincidencias, { titulo: 'Más', filas: alternativas }];
    const porId = new Map([...secciones, ...opcionesTarea, ...opcionesProyecto].map(o => [o.id, o]));
    const abiertas = [...tareasUI.abiertas].reverse();
    const ids = [...recientes, ...abiertas.flatMap(id => {
      const tarea = tareas.find(t => t.id === id);
      return tarea ? [`t-${id}`, `p-${tarea.proyecto.id}`] : [];
    })];
    const contexto = nav.proyecto
      ? [...habilitadas.map(id => `escritorio-${id}`), 'c-terminal-activa', 'c-cerrar-tarea', 'c-tarea']
      : nav.seccion === 'apps' ? ['c-nueva-app', 'c-tarea']
      : nav.seccion === 'bot-quimera' ? ['escritorio-nueva-conversacion', 'c-tarea']
      : ['c-tarea', 'escritorio-nuevo-proyecto'];
    const porIds = (lista: string[]) => lista.flatMap(id => porId.get(id) ?? []);
    const accesos = ['hoy', 'lista-proyectos', 'bot-quimera', 'apps', 'agentes', 'notas', 'cupos'];
    return sugerenciasPaleta(opcionesTarea.filter(o => o.estado === 'necesita'), porIds(ids), porIds(contexto),
      accesos.flatMap(id => secciones.find(o => o.destino === id) ?? []));
  });
  const opciones = $derived(grupos.flatMap(grupo => grupo.filas));
  const indices = $derived(new Map(opciones.map((opcion, indice) => [opcion.id, indice])));
  const elegida = $derived(opciones[indices.get(idElegido ?? '') ?? 0]);

  function elegir(o: Opcion | undefined, evento: MouseEvent | KeyboardEvent) {
    if (!o) return;
    if (!evento.detail) tareasUI.origenPaleta = null;
    cerrar();
    o.accion(evento);
  }
  async function mover(tecla: 'ArrowUp' | 'ArrowDown') {
    const indice = opciones.indexOf(elegida);
    if (indice < 0) return;
    const total = opciones.length;
    const conVuelta = tecla === 'ArrowUp' && indice === 0 ? 'End'
      : tecla === 'ArrowDown' && indice === total - 1 ? 'Home' : tecla;
    const destino = siguienteFila(conVuelta, indice, total);
    if (destino === null) return;
    apuntar(opciones[destino].id, 'teclado');
    await tick();
    desplazarHacia(lista?.querySelector<HTMLElement>('[aria-selected="true"]'), { bloque: 'nearest', margen: 8, dur: .2 });
  }
  function teclasCampo(e: KeyboardEvent) {
    if (e.isComposing || e.altKey || e.metaKey || e.ctrlKey) return;
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); void mover(e.key); }
    else if (e.key === 'Enter') { e.preventDefault(); elegir(elegida, e); }
  }
  function teclasDialogo(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === 'Tab') { e.preventDefault(); campo?.focus({ preventScroll: true }); }
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); tareasUI.origenPaleta = null; cerrar(); }
  }
  function escribir(evento: Event & { currentTarget: HTMLInputElement }) {
    consulta = evento.currentTarget.value;
    idElegido = undefined;
    deslizar = null;
    if (lista) lista.scrollTop = 0;
  }
  function teclasGlobales(e: KeyboardEvent) {
    if (e.defaultPrevented || e.repeat || e.isComposing || document.querySelector('[aria-modal="true"]') && !tareasUI.buscarAbierto) return;
    const mod = esMac ? e.metaKey : e.ctrlKey;
    const cerrarConJ = tareasUI.buscarAbierto && mod && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 'j';
    if (!cerrarConJ && (e.target as HTMLElement)?.closest('input,textarea,select,[contenteditable="true"]')) return;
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
    if (!tareasUI.buscarAbierto) {
      const volver = origen;
      const saliente = untrack(() => dialogo);
      origen = null;
      consulta = '';
      idElegido = undefined;
      focoListo = false;
      void tick().then(() => {
        const activo = document.activeElement;
        if (!tareasUI.buscarAbierto && (activo === document.body || saliente?.contains(activo)) && volver?.getClientRects().length) {
          volver.focus({ preventScroll: true });
        }
      });
      return;
    }
    entranFilas = true;
    origen = document.activeElement as HTMLElement;
    void tick().then(() => { entranFilas = false; if (tareasUI.buscarAbierto) campo?.focus({ preventScroll: true }); });
  });

  // El campo conserva el foco real del combobox. El resaltado sigue a la opción activa.
  function apuntar(id: string, modo: typeof deslizar) {
    if (id === elegida?.id) return;
    deslizar = modo;
    idElegido = id;
  }
  $effect(() => {
    const fila = elegida && lista?.querySelector<HTMLElement>(`#op-${CSS.escape(elegida.id)}`)?.parentElement;
    const modo = deslizar; deslizar = null;
    if (!foco) return;
    if (!fila) { foco.style.opacity = '0'; focoListo = false; return; }
    const indicador = foco;
    function colocar(elemento: HTMLElement, animar: boolean) {
      const y = elemento.offsetTop;
      indicador.style.height = `${elemento.offsetHeight}px`;
      indicador.style.opacity = '1';
      if (animar) llevarA(indicador, { y }, { dur: modo === 'teclado' ? .16 : .24, curva: 'seleccion' });
      else {
        cancelar(indicador);
        indicador.style.transform = `translateY(${y}px)`;
      }
    }
    colocar(fila, !!modo && focoListo && !movimientoReducido());
    focoListo = true;
    const medidas = new ResizeObserver(() => {
      if (indicador.style.height !== `${fila.offsetHeight}px`) colocar(fila, false);
    });
    medidas.observe(fila);
    return () => { medidas.disconnect(); cancelar(indicador); };
  });

  const sinCoincidencias = $derived(!!consulta.trim() && !coincidencias.length && !buscandoSkills);
</script>

<svelte:window onkeydown={teclasGlobales} />

{#snippet resultado(o: Opcion, indice: number)}
  <div class="fila-buscador" use:entradaResultado={indice} role="presentation">
    <BotonPagina id={`op-${o.id}`} class="opcion" tamano="fila" variante="discreto" role="option" tabindex={-1} data-fila
      aria-selected={o.id === elegida?.id} onmousemove={() => apuntar(o.id, 'puntero')}
      onfocus={() => apuntar(o.id, 'teclado')} onmousedown={e => e.preventDefault()} onclick={e => elegir(o, e)}>
      <span class="icono" class:atencion={o.estado === 'necesita' || o.estado === 'error'}
        class:trabaja={o.estado === 'trabajando'} aria-hidden="true">
        {#if o.lados}<FiguraProyecto lados={o.lados} tamano={28} gruesa />
        {:else}<Icono nombre={o.estado ? iconoEstado[o.estado] : o.icono ?? 'panel'} tamano={19} />{/if}
      </span>
      <span class="texto">
        <span class="nombre">{o.titulo}</span>
        {#if o.detalle}<small class:atencion={o.estado === 'necesita' || o.estado === 'error'} class:trabaja={o.estado === 'trabajando'}>{o.detalle}</small>{/if}
      </span>
      {#if o.tecla}
        <span class="atajo" aria-label={`Atajo ${teclasAtajo(o.tecla, esMac).join(' ')}`}>
          {#each teclasAtajo(o.tecla, esMac) as tecla, n (n)}<kbd>{tecla}</kbd>{/each}
        </span>
      {/if}
    </BotonPagina>
  </div>
{/snippet}

{#if tareasUI.buscarAbierto}
  <Portal>
    <div class="fondo-buscador" transition:alternarMovimiento|global={veloPaleta} role="presentation"
      onclick={(e) => { if (e.target === e.currentTarget) cerrar(); }}>
      <div class="paleta" bind:this={dialogo} transition:alternarMovimiento|global={efectoPaleta} role="dialog"
        tabindex="-1" aria-modal="true" aria-label="Buscar o ejecutar" onkeydown={teclasDialogo}>
        {#snippet buscar()}
          <div class="campo-buscador">
            <span class="lupa"><Icono nombre="buscar" tamano={24} /></span>
            <input bind:this={campo} value={consulta} oninput={escribir} onkeydown={teclasCampo}
              placeholder="Buscar o ir a…" aria-label="Buscar o ejecutar" role="combobox" aria-autocomplete="list"
              aria-expanded="true" aria-controls="paleta-lista" aria-activedescendant={elegida ? `op-${elegida.id}` : undefined} />
            <kbd>Esc</kbd>
          </div>
          <div class="estado-busqueda" role="status">{buscandoSkills ? 'Buscando en Skills…' : ''}</div>
        {/snippet}
        <PaginaQuimera etiqueta="Buscador" foco={buscar}>
          <div class="lista-buscador" bind:this={lista} use:scrollSuave>
            <div role="status">
              {#if sinCoincidencias}
                <VacioPagina frase="No hay coincidencias">
                  {#snippet accion()}{/snippet}
                </VacioPagina>
              {/if}
            </div>
            <div class="filas" id="paleta-lista" role="listbox" aria-label="Resultados" use:navegarFilas>
              <span class="seleccion" bind:this={foco} aria-hidden="true"></span>
              {#each grupos as grupo (grupo.titulo)}
                <div class="grupo" role="group" aria-label={grupo.titulo}>
                  {#if grupo.titulo === 'Más' && !coincidencias.length}
                    {#each grupo.filas as o (o.id)}{@render resultado(o, indices.get(o.id) ?? 0)}{/each}
                  {:else}
                    <SeccionPagina titulo={grupo.titulo}>
                      {#each grupo.filas as o (o.id)}{@render resultado(o, indices.get(o.id) ?? 0)}{/each}
                    </SeccionPagina>
                  {/if}
                </div>
              {/each}
            </div>
          </div>
        </PaginaQuimera>
        <div class="pie-buscador">
          <span><kbd>↑</kbd><kbd>↓</kbd> Moverse</span>
          <span><kbd>↵</kbd> Abrir</span>
          <span class="cerrar-atajo"><kbd>{esMac ? '⌘' : 'Ctrl'}</kbd><kbd>K</kbd> Cerrar</span>
        </div>
      </div>
    </div>
  </Portal>
{/if}

{#if modalApp}<NuevaTarea abierto appEscritorio alCerrar={() => modalApp = false} />{/if}
<NuevaTarea abierto={modalTarea} proyectoInicial={nav.proyecto ?? ''} alCerrar={() => (modalTarea = false)} />

<style>
  .fondo-buscador {
    position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center;
    padding: min(9vh, 86px) 16px 16px; background: var(--velo-escritorio);
  }
  .paleta {
    container-type: inline-size; width: min(680px, 100%); max-height: min(755px, 85dvh); display: flex; flex-direction: column;
    overflow: hidden; border-radius: 0; background: linear-gradient(180deg,var(--hoy-suave-hover) -30%,var(--hoy-fila) 60%); color: var(--txt); font: 15px/1.35 var(--sans);
    clip-path: polygon(20px 0,100% 0,100% calc(100% - 34px),calc(100% - 20px) 100%,0 100%,0 34px);
  }
  .paleta :global(.pagina-quimera), .paleta :global(.pagina-quimera > .ancho) {
    display: flex; flex-direction: column; flex: 1; overflow: hidden; width: 100%; min-height: 0; background: transparent !important;
  }
  .paleta :global(.pagina-quimera > .ancho > .foco) { padding: 18px 26px 12px; }
  .paleta :global(.pagina-quimera > .ancho > .contenido) { display: flex; flex: 1; min-height: 0; padding: 0; gap: 0; }
  /* La misma regla que lleva el menú y la barra de abajo. */
  .campo-buscador { --raya: color-mix(in srgb,var(--txt3) 42%,transparent);
    display: flex; align-items: center; gap: 13px; padding-bottom: 14px; border-bottom: 1px solid var(--raya);
    background: repeating-linear-gradient(90deg,var(--raya) 0 1px,transparent 1px 50px) 0 100%/100% 8px no-repeat,repeating-linear-gradient(90deg,var(--raya) 0 1px,transparent 1px 10px) 0 100%/100% 4px no-repeat; }
  .campo-buscador .lupa { display: grid; place-items: center; flex: none; width: 28px; color: var(--txt2); }
  .campo-buscador input {
    flex: 1; width: 0; min-width: 0; min-height: 46px; padding: 0; background: transparent;
    border: 0; border-radius: 0; outline: 0; color: var(--hoy-titulo); caret-color: var(--hoy-titulo);
    font: 700 clamp(29px, 5.5cqi, 38px)/1.12 var(--titulo); letter-spacing: -.025em;
  }
  .campo-buscador input::placeholder { color: var(--txt2); }
  .estado-busqueda { color: var(--txt2); font-size: 13px; padding-inline-start: 41px; }
  .estado-busqueda:not(:empty) { padding-block: 4px 0; }
  .lista-buscador {
    flex: 1; min-height: 0; overflow: auto; overscroll-behavior: contain;
    padding: 0 16px 12px; scrollbar-gutter: stable; scroll-padding-block: 8px;
  }
  .filas { position: relative; display: grid; gap: 10px; }
  .grupo :global(header) { margin: 0 0 2px; padding-inline: 12px; }
  .grupo :global(h2) { font-size: 19px; }
  .seleccion {
    position: absolute; inset: 0 0 auto; pointer-events: none; opacity: 0;
    background: var(--hoy-suave-hover); clip-path: polygon(0 0,100% 0,calc(100% - 13px) 100%,0 100%);
  }
  .fila-buscador :global(.opcion) {
    position: relative; display: grid; grid-template-columns: 28px minmax(0, 1fr) auto;
    justify-items: start; align-items: center; gap: 12px; width: 100%; min-height: 44px;
    padding: 4px 20px 4px 11px; border: 0; border-radius: 0; text-align: start; color: var(--txt);
  }
  .fila-buscador :global(.opcion:hover:not(:disabled)) { background: transparent; }
  .fila-buscador :global(.opcion:focus-visible) { outline: 2px solid var(--hoy-titulo); outline-offset: -2px; }
  .icono { display: grid; place-items: center; width: 28px; color: var(--txt2); }
  .texto { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 10px; min-width: 0; overflow-wrap: anywhere; }
  .nombre { font: 600 15px/1.25 var(--sans); }
  .texto small { font: 400 13px/1.35 var(--sans); color: var(--txt2); }
  .atencion, .texto small.atencion { color: var(--hoy-rojo-texto); }
  .trabaja, .texto small.trabaja { color: var(--hoy-verde); }
  .atajo, .pie-buscador, .pie-buscador > span { display: flex; align-items: center; gap: 4px; }
  kbd {
    padding: 2px 6px; min-width: 1.55em; border: 0; border-radius: 2px;
    text-align: center; background: var(--hoy-suave); color: var(--txt2); font: 500 13px/1.2 var(--sans);
  }
  .pie-buscador { flex-wrap: wrap; gap: 8px 16px; padding: 10px 26px 14px; color: var(--txt2); font-size: 13px; }
  .cerrar-atajo { margin-inline-start: auto; }
  .lista-buscador :global(.vacio-pagina) { padding: 4px 12px 12px; gap: 0; }
  @container (max-width: 420px) {
    .paleta :global(.pagina-quimera > .ancho > .foco) { padding-inline: 16px; }
    .lista-buscador { padding-inline: 6px; }
    .fila-buscador :global(.opcion) { gap: 8px; }
  }
</style>
