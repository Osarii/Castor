<script lang="ts">
  import ReauditarFase from '$lib/modulos/persistente/ReauditarFase.svelte';
  import { detalleAuditoria, faseConAuditoriaIncompleta, medidasAuditoria, tituloAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
  import { flushSync, tick, untrack } from 'svelte';
  import { abrirPestanaTarea, cargarProyectos, cargarTareas, proyectos, tareasUI, tareasVisibles, usarNavegacion, type TareaVisible } from '$lib/estado';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { abrirDesdeFila, abrirDesdeIcono } from '$lib/modulos/proyecto/movimientoProyecto';
  import { invoke } from '@tauri-apps/api/core';
  import type { ListadoConsumo } from '$lib/servicios/consumo';
  import { conPlazo } from '$lib/util/conPlazo';
  import { enTauri } from '$lib/util/tauri';
  import type { Seccion } from '$lib/estado/navegacion.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import { numeroCR, seccionDeHoy } from '$lib/shell/navegacionModelo';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { a, desde, desplegarAcordeon, flip, fotogramas, grupo, progreso, relleno } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { plegable } from '$lib/ui/transicion';
  import ProgresoProyecto from '$lib/ui/ProgresoProyecto.svelte';
  import type { usarBitacora } from '$lib/shell/bitacora.svelte';
  import { cierresDelDia } from '$lib/modulos/tablero/resumenTableroModelo';
  import { fechaHoy, faseParaAprobar, guardarPlegadoHoy, leerPlegadoHoy, limitarTerminadas, llamadasRegistradasHoy, progresoProyecto,
    resumenEnCalma, seccionAbierta, seccionesHoy, tareasEnHoy, type IdSeccionHoy } from './hoyModelo';

  let { tareas, verificadas, bitacora, avances, agentes, cargandoAgentes, sinActualizar, nuevo }: {
    tareas: TareaVisible[]; verificadas: TareaVisible[]; bitacora: ReturnType<typeof usarBitacora<number>>;
    avances: Map<string, ReturnType<typeof progresoProyecto>>;
    agentes: number; cargandoAgentes: boolean; sinActualizar: boolean; nuevo: () => void;
  } = $props();
  const navegacion = usarNavegacion();
  let reservadas = $state<Record<string, TareaVisible>>({});
  let confirmadas = $state<Record<string, boolean>>({});
  const { necesitan, enCurso } = $derived(tareasEnHoy(tareas, reservadas));
  const errorCierres = $derived(bitacora.fallos.length > 0);
  const rellenos = new Map<string, number>();
  let aviso = $state('');
  let error = $state('');
  let cuerpo: HTMLElement;
  let dia = $state(new Date());
  const fecha = $derived(fechaHoy(dia));
  const hora = new Intl.DateTimeFormat('es-CR', { hour: '2-digit', minute: '2-digit' });
  const fechaCierre = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium', timeStyle: 'short' });
  const almacen = typeof window === 'undefined' ? undefined : {
    getItem: (clave: string) => window.localStorage.getItem(clave),
    setItem: (clave: string, valor: string) => window.localStorage.setItem(clave, valor),
  };
  let plegado = $state(leerPlegadoHoy(almacen));
  let todas = $state(false);
  const cierres = $derived(cierresDelDia(verificadas, bitacora.datos, dia));
  const vistaTerminadas = $derived(limitarTerminadas(cierres.terminadas, todas));
  const grupos = $derived(seccionesHoy.map(grupo => {
    const filas = grupo.id === 'hoy' ? necesitan : grupo.id === 'en-curso' ? enCurso : vistaTerminadas.filas.map(fila => fila.tarea);
    const cantidad = grupo.id === 'terminadas-hoy' ? cierres.terminadas.length : filas.length;
    return { ...grupo, filas, cantidad, abierto: seccionAbierta(cantidad, plegado[grupo.id]) };
  }));
  const hayTareas = $derived(grupos.some(grupo => grupo.cantidad));
  const cargando = $derived(!proyectos.cargado || tareasUI.cargando && !tareasUI.cargado);
  const pendientes = $derived(necesitan.length + enCurso.length);
  const resumen = $derived(resumenEnCalma(pendientes, proyectos.lista, verificadas, bitacora.datos));
  let consumo = $state.raw<ListadoConsumo>();
  const llamadas = $derived(consumo && llamadasRegistradasHoy(consumo.filas, dia));
  let porPuntero = false;

  $effect(() => {
    void dia;
    if (cargando || pendientes || !enTauri()) return;
    let vigente = true;
    consumo = undefined;
    void conPlazo(invoke<ListadoConsumo>('listar_consumo'), 'Consumo no disponible').then(
      datos => { if (vigente) consumo = datos; },
      () => { /* El acceso al detalle sigue disponible en la barra de herramientas. */ },
    );
    return () => { vigente = false; };
  });

  function alternar(id: IdSeccionHoy, evento: MouseEvent) {
    porPuntero = evento.detail > 0;
    flushSync(() => {
      plegado[id] = !plegado[id];
      if (id === 'terminadas-hoy' && !plegado[id]) todas = false;
    });
    porPuntero = false;
    guardarPlegadoHoy(plegado, almacen);
  }

  $effect(() => {
    const seccion = seccionDeHoy(navegacion.nav.seccion);
    void navegacion.nav.solicitudHoy;
    if (!seccion || cargando || seccion === 'terminadas-hoy' && bitacora.cargando) return;
    untrack(() => { plegado[seccion] = false; });
    let vigente = true;
    void tick().then(() => {
      if (!vigente) return;
      const boton = document.getElementById(seccion)?.querySelector<HTMLButtonElement>('h3 button');
      boton?.scrollIntoView({ block: 'start' });
      if (!cuerpo?.contains(document.activeElement)) boton?.focus({ preventScroll: true });
    });
    return () => { vigente = false; };
  });

  let actualizando = $state(false);
  const actividad = $derived(cargandoAgentes ? 'Consultando agentes…' : sinActualizar && !agentes
    ? 'Actividad de agentes sin actualizar'
    : `${numeroCR.format(agentes)} ${agentes === 1 ? 'agente trabajando' : 'agentes trabajando'}${sinActualizar ? ' · Sin actualizar' : ''}`);
  async function actualizar() {
    if (actualizando) return;
    actualizando = true;
    dia = new Date();
    try { await cargarProyectos(); await cargarTareas(true); bitacora.actualizar(); }
    finally { actualizando = false; }
  }

  function abrir(tarea: TareaVisible, evento: MouseEvent, seccion: IdSeccionHoy, fase?: string, origen: Seccion = seccion) {
    abrirPestanaTarea(tarea.id);
    abrirDesdeFila(navegacion.nav, tarea.id, evento, true, origen);
    if (fase || tarea.estado === 'necesita' || seccion === 'terminadas-hoy') abrirTareaTablero(tarea.proyecto.id, tarea.id, fase);
    else {
      navegacion.irTarea(tarea.proyecto.id, tarea.id, tareasUI.pestanas[tarea.id] ?? 'chat');
    }
  }

  async function aprobar(tarea: TareaVisible, evento: MouseEvent) {
    const vigente = tareasVisibles().find(t => t.id === tarea.id);
    const fase = vigente && faseParaAprobar(vigente);
    if (!fase) { abrir(tarea, evento, 'hoy'); return; }
    if (reservadas[tarea.id] || !window.confirm(`¿Continuar la fase «${fase.id}» de «${tarea.titulo}»? Puede iniciar agentes y usar cuota.`)) return;
    const boton = evento.currentTarget as HTMLElement;
    const fila = boton.closest<HTMLElement>('li')!;
    const porPuntero = evento.detail > 0;
    reservadas[tarea.id] = tarea;
    error = ''; aviso = '';
    try {
      const actualizado = await servicioObjetivos.aprobarTarea(tarea.id, fase.id, 'boton:Hoy');
      flushSync(() => { confirmadas[tarea.id] = true; });
      const anterior = tareasUI.objetivos.findIndex(objetivo => objetivo.id === actualizado.id);
      if (anterior >= 0 && tareasUI.objetivos[anterior] === vigente.objetivo) tareasUI.objetivos[anterior] = actualizado;
      const marca = boton.querySelector<HTMLElement>('.marca');
      if (porPuntero && fila.isConnected) {
        await grupo(movimientoReducido()
          ? [a(fila, { opacidad: 0 }, { dur: .12, fundirReducido: true })]
          : [
            fotogramas(boton, [1, .8, 1.12, 1].map(escala => ({ transform: `scale(${escala})` })), .48, 'resorte'),
            ...(marca ? [desde(marca, { rotar: -20 }, { dur: .48, curva: 'resorte' })] : []),
            fotogramas(fila, [{ opacity: 1 }, { opacity: .85, transform: 'scaleY(1)' }, { opacity: 0, transform: 'scaleY(.76)' }], .48),
          ]).terminado;
      }
      aviso = 'Fase autorizada.';
      void cargarTareas(true);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      const foco = fila.contains(document.activeElement);
      const retirar = () => {
        delete reservadas[tarea.id];
        delete confirmadas[tarea.id];
        fila.style.removeProperty('opacity');
      };
      if (confirmadas[tarea.id] && porPuntero && fila.isConnected) {
        const vecinas = [...(cuerpo?.querySelectorAll<HTMLElement>('li[data-origen-tarea]') ?? [])].filter(el => el !== fila);
        flip(vecinas, () => flushSync(retirar), { dur: .26, soloTrasladar: true });
      } else retirar();
      if (foco) {
        await tick();
        if (!fila.isConnected) (cuerpo?.querySelector<HTMLElement>('button[data-fila]') ?? cuerpo)?.focus();
      }
    }
  }
</script>

<div class="hoy vista-escritorio">
  <BarraHerramientas titulo="Hoy" subtitulo={`${fecha} · ${actividad}`} recorrido="trabajando">
    <button class="control-vista" onclick={() => navegacion.irSeccion('consumo')}>Ver consumo</button>
    <button class="control-vista" disabled={actualizando || proyectos.cargando || tareasUI.cargando} onclick={actualizar}><Icono nombre="girando" />Actualizar</button>
    <details class="popover-vista" use:plegable={{ popover: true }}>
      <summary class="control-vista icono-vista" aria-label="Más opciones de Hoy" title="Más opciones"><Icono nombre="ordenar" /></summary>
      <div class="contenido-popover-vista">
        <button class="control-vista" data-cierra-popover onclick={() => navegacion.irSeccion('concentracion')}>Concentración</button>
      </div>
    </details>
    <a class="enlace" href="#actividad" onclick={e => { e.preventDefault(); navegacion.irSeccion('actividad'); }}>Actividad</a>
    <button class="control-vista primaria-vista" use:relleno onclick={nuevo}><EtiquetaRodante><Icono nombre="mas" />Nuevo proyecto</EtiquetaRodante></button>
  </BarraHerramientas>
  <div class="cuerpo-hoy" data-recorrido="bandeja" bind:this={cuerpo} tabindex="-1">
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if aviso}<p class="confirmacion" role="status">{aviso}</p>{/if}
    {#if cargando}
      <EstadoVacio tipo={proyectos.error ? 'error' : 'cargando'} titulo={proyectos.error?.mensaje ?? 'Cargando tareas…'}>
        {#if proyectos.error}<button class="control-vista" onclick={() => void cargarProyectos()}>Reintentar</button>{/if}
      </EstadoVacio>
    {:else}
      {#if tareasUI.error}
        <p class="error" role="status">Tareas sin actualizar <button class="control-vista" onclick={() => void cargarTareas()}>Reintentar</button></p>
      {/if}
      {#if bitacora.cargando}
        <p role="status">Consultando la bitácora de cierres…</p>
      {:else if errorCierres}
        <p class="error" role="status">No se pudieron consultar todos los cierres. <button class="control-vista" onclick={bitacora.actualizar}>Reintentar</button></p>
      {:else if cierres.sinFecha}
        <p role="status">{numeroCR.format(cierres.sinFecha)} {cierres.sinFecha === 1 ? 'tarea verificada sin fecha de cierre' : 'tareas verificadas sin fecha de cierre'}.</p>
      {/if}
      {#if resumen}
        <div class="resumen-hoy">
          <header class="estado-hoy">
            <span class="sello-hoy"><Icono nombre={tareasUI.error ? 'reloj' : 'sol'} /></span>
            <div>
              <h3>{tareasUI.error ? 'Resumen de Hoy' : 'Todo al día'}</h3>
              {#if !tareasUI.error}<p>No hay tareas que necesiten tu atención ni tareas en curso.</p>{/if}
            </div>
          </header>
          <div class="tarjetas-hoy">
            <Tarjeta titulo="Proyectos recientes">
              {#if resumen.recientes.length}
                <ul use:navegarFilas>
                  {#each resumen.recientes as proyecto (proyecto.id)}
                    <li>
                      <button class="fila fila-resumen" data-fila data-proyecto-hoy={proyecto.id} onclick={evento => {
                        abrirDesdeIcono(navegacion.nav, proyecto.id, evento, `[data-proyecto-hoy="${CSS.escape(proyecto.id)}"]`, navegacion.nav.seccion);
                        navegacion.irProyecto(proyecto.id);
                      }}>
                        <span class="icono-fila"><Icono nombre="maletin" /></span>
                        <span class="texto"><strong>{proyecto.nombre}</strong><small>{proyecto.estadoTexto}</small></span>
                        <Icono nombre="sig" />
                      </button>
                    </li>
                  {/each}
                </ul>
              {:else}
                <p>Crea un proyecto para organizar tus tareas y consultar su avance aquí.</p>
              {/if}
            </Tarjeta>
            <div class="tarjetas-detalle">
              <Tarjeta titulo="Último cierre registrado">
                {#if resumen.ultimoCierre}
                  {@const { tarea, fecha } = resumen.ultimoCierre}
                  <button class="fila fila-resumen" data-origen-tarea={tarea.id} onclick={e => abrir(tarea, e, 'terminadas-hoy', undefined, navegacion.nav.seccion)}>
                    <span class="hecho"><Icono nombre="hecho" /></span>
                    <span class="texto"><strong>{tarea.titulo}</strong><small>{tarea.proyecto.nombre}</small></span>
                    <Icono nombre="sig" />
                  </button>
                  <time class="fecha-cierre" datetime={new Date(fecha).toISOString()}>{fechaCierre.format(fecha)}</time>
                {:else if !bitacora.cargando && !errorCierres}
                  <p>Las tareas verificadas con fecha de cierre aparecerán aquí.</p>
                {:else}
                  <p>{bitacora.cargando ? 'Consultando la bitácora…' : 'Cierres sin actualizar.'}</p>
                {/if}
              </Tarjeta>
              {#if llamadas !== undefined}
                <Tarjeta titulo="Consumo de hoy">
                  <div class="uso-hoy"><strong>{numeroCR.format(llamadas)}</strong><span>{llamadas === 1 ? 'llamada registrada' : 'llamadas registradas'}</span></div>
                </Tarjeta>
              {/if}
            </div>
          </div>
        </div>
      {/if}
      {#if hayTareas || !resumen}
        {#each grupos as grupo (grupo.id)}
          <section id={grupo.id} class="grupo-hoy" class:atencion={grupo.id === 'hoy'} class:vacia={!grupo.cantidad}>
            <h3><button class="encabezado" aria-controls={`filas-${grupo.id}`} aria-expanded={grupo.abierto}
              aria-disabled={!grupo.cantidad} onclick={e => { if (grupo.cantidad) alternar(grupo.id, e); }}>
              <span data-chevron aria-hidden="true"><Icono nombre="sig" /></span>{grupo.titulo}<small>{numeroCR.format(grupo.cantidad)}</small>
            </button></h3>
            <div id={`filas-${grupo.id}`} class="recorte-acordeon" inert={!grupo.abierto}
              use:desplegarAcordeon={{ abierto: grupo.abierto, animar: () => porPuntero }}>
              <div class="caja-acordeon">
                <div>
                  <ul use:navegarFilas>
                    {#each grupo.filas as tarea (tarea.id)}
                      {@const auditoria = faseConAuditoriaIncompleta(tarea.objetivo.tareas)}
                      {@const fase = tarea.objetivo.tareas.findIndex(f => f.estado === 'en_curso')}
                      {@const aprobarFase = grupo.id === 'hoy' ? faseParaAprobar(tarea) : undefined}
                      {@const avance = avances.get(tarea.proyecto.id)}
                      <li data-origen-tarea={tarea.id}>
                        {#if grupo.id === 'terminadas-hoy'}
                          <span class="hecho"><Icono nombre="hecho" /></span>
                        {:else}
                          <button class="casilla pulsar-fila" class:marcada={confirmadas[tarea.id]} aria-disabled={!!reservadas[tarea.id]}
                            aria-label={aprobarFase ? `Autorizar fase ${aprobarFase.id} de ${tarea.titulo}` : `Abrir ${tarea.titulo}`}
                            onclick={e => { if (!reservadas[tarea.id]) grupo.id === 'hoy' ? void aprobar(tarea, e) : abrir(tarea, e, grupo.id); }}>
                            {#if confirmadas[tarea.id]}<span class="marca"><Icono nombre="check" /></span>{/if}
                          </button>
                        {/if}
                        <button class="fila" data-fila onclick={e => abrir(tarea, e, grupo.id)}>
                          <span class="texto">
                            <strong>{tarea.titulo}</strong><small>{#if avance}<ProgresoProyecto {...avance} />{/if}{tarea.proyecto.nombre}</small>
                            {#if auditoria}
                              <small title={detalleAuditoria(auditoria.motivo)}>{tituloAuditoriaIncompleta(auditoria.motivo)}</small>
                              {#if medidasAuditoria(auditoria.motivo)}<small>{medidasAuditoria(auditoria.motivo)}</small>{/if}
                            {/if}
                          </span>
                          {#if grupo.id === 'en-curso' && fase >= 0}
                            <span class="segmentos" role="img" aria-label={`Fase ${numeroCR.format(fase + 1)} de ${numeroCR.format(tarea.objetivo.tareas.length)}`}
                              title={tarea.objetivo.tareas[fase]?.criterio}>
                              {#each tarea.objetivo.tareas as paso, i (paso.id)}
                                <i class:hecha={paso.estado === 'verificada'} class:actual={i === fase}><b use:progreso={{ valor: paso.estado === 'verificada' || i === fase ? 1 : 0, id: `${tarea.id}:${paso.id}`, valores: rellenos, entrada: false }}></b></i>
                              {/each}
                            </span>
                          {/if}
                          {#if grupo.id === 'terminadas-hoy'}
                            <time datetime={new Date(bitacora.datos[tarea.id]).toISOString()}>{hora.format(bitacora.datos[tarea.id])}</time>
                          {:else}<code title={tarea.id}>{tarea.id.slice(0,8)}</code>{/if}
                        </button>
                        {#if auditoria && grupo.id === 'hoy'}<ReauditarFase objetivo={tarea.id} fase={auditoria} compacto />{/if}
                      </li>
                    {/each}
                  </ul>
                  {#if grupo.id === 'terminadas-hoy' && vistaTerminadas.verTodas}
                    <a class="enlace ver-todas" href="#terminadas-hoy" onclick={async e => {
                      e.preventDefault();
                      const seccion = e.currentTarget.closest('section');
                      todas = true;
                      await tick();
                      seccion?.querySelector<HTMLElement>('li:nth-child(9) [data-fila]')?.focus();
                    }}>Ver todas</a>
                  {/if}
                </div>
              </div>
            </div>
          </section>
        {/each}
      {/if}
    {/if}
  </div>
</div>

<style>
  .hoy { display:flex; flex-direction:column; height:100%; }
  .cuerpo-hoy { flex:1; min-height:0; overflow:auto; padding:28px clamp(14px, 4cqw, 30px) 16px; display:flex; flex-direction:column; }
  p { margin:7px 0; color:var(--txt2); font-size:var(--f-base); }
  h3 { margin:0; }
  .encabezado { color:var(--txt2); display:flex; align-items:center; gap:6px; width:max-content; min-height:32px; padding:0 4px; font-size:var(--f-base); font-weight:600; }
  .encabezado:not([aria-disabled='true']):hover,.enlace:hover { color:var(--txt); }
  .encabezado [data-chevron] { display:grid; place-items:center; }
  .encabezado [data-chevron] :global(.ic) { width:12px; height:12px; }
  .encabezado small { font:var(--f-etiqueta) var(--mono); }
  .atencion .encabezado { color:var(--atn); }
  .vacia .encabezado { color:var(--txt3); cursor:default; }
  .enlace { display:inline-flex; align-items:center; min-height:32px; padding:0 6px; color:var(--txt2); font-size:var(--f-sec); text-decoration:none; }
  .ver-todas { margin-inline-start:28px; }
  .hecho { display:grid; place-items:center; flex:none; width:30px; color:var(--ok); }
  .grupo-hoy + .grupo-hoy { margin-block-start:12px; }
  ul { margin:0; padding:0; list-style:none; }
  li { contain:layout paint; display:flex; align-items:center; gap:4px; min-width:0; border-radius:8px; border-bottom:1px solid var(--linea); }
  li:hover { background:var(--hover); }
  .casilla { display:grid; place-items:center; flex:none; width:30px; height:32px; border-radius:8px; position:relative; }
  .casilla::before { content:''; width:15px; height:15px; border:1px solid var(--txt3); border-radius:50%; grid-area:1/1; }
  .atencion .casilla::before { border-color:var(--atn); }
  .casilla.marcada::before { background:var(--pri); border-color:var(--pri); }
  .marca { grid-area:1/1; display:grid; place-items:center; color:var(--sobre-pri); }
  .marca :global(.ic) { width:12px; height:12px; }
  .fila { display:flex; align-items:center; gap:10px; flex:1; min-width:0; min-height:36px; text-align:start; padding:2px 8px 2px 0; border-radius:8px; }
  .texto { display:grid; flex:1; min-width:0; }
  .texto strong { overflow:hidden; white-space:nowrap; text-overflow:ellipsis; font-size:var(--f-base); font-weight:600; }
  .texto small { display:flex; align-items:center; gap:5px; color:var(--txt2); overflow:hidden; white-space:nowrap; font-size:var(--f-sec); }
  .texto small :global(.pastel) { width:10px; height:10px; }
  .segmentos { display:flex; gap:2px; width:clamp(24px, 10cqw, 72px); min-width:0; }
  .segmentos i { flex:1; min-width:0; height:3px; border-radius:2px; background:var(--panel-2); overflow:hidden; }
  .segmentos b { display:block; height:100%; transform-origin:left; background:var(--progreso-tinta); }
  .segmentos .actual b { opacity:.65; }
  code,time { color:var(--txt3); font:var(--f-etiqueta) var(--mono); }
  .resumen-hoy { display:grid; gap:14px; margin-bottom:14px; }
  .estado-hoy { display:flex; align-items:center; gap:14px; padding:16px; border:1px solid var(--linea); border-radius:12px; background:linear-gradient(110deg, color-mix(in srgb, var(--boton-pri) 10%, var(--panel)), var(--panel) 70%); }
  .estado-hoy h3 { font-size:1.25rem; }
  .resumen-hoy p { margin:4px 0 0; line-height:1.45; }
  .sello-hoy { display:grid; place-items:center; flex:none; width:40px; height:40px; border-radius:10px; color:var(--boton-pri); background:var(--panel); border:1px solid var(--linea); }
  .tarjetas-hoy { display:grid; grid-template-columns:1.3fr 1fr; gap:12px; align-items:start; }
  .tarjetas-detalle { display:grid; gap:12px; min-width:0; }
  .fila-resumen { width:100%; min-height:36px; padding:4px 6px; }
  .fila-resumen:hover { background:var(--hover); }
  .fila-resumen .hecho,.icono-fila { width:22px; flex:none; display:grid; place-items:center; }
  .icono-fila { color:var(--txt2); }
  .fecha-cierre { padding-inline:6px; }
  .uso-hoy { display:flex; flex-wrap:wrap; align-items:baseline; gap:6px 10px; color:var(--txt2); }
  .uso-hoy strong { color:var(--txt); font-size:1.25rem; font-variant-numeric:tabular-nums; }
  @container ventana (max-width: 580px) { .tarjetas-hoy { grid-template-columns:minmax(0,1fr); } }
  .error { color:var(--rojo); }
  .confirmacion { color:var(--ok); }
</style>
