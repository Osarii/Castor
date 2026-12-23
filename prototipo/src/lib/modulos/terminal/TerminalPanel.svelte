<script lang="ts">

  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import { tareasVisibles } from '$lib/estado/tareas.svelte';
  import { agruparTareas } from '../hoy/hoyModelo';
  import { ladosDeTareas } from '../hoy/portadaHoyModelo';
  import FiguraProyecto from '../hoy/FiguraProyecto.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { getContext } from 'svelte';
  import { proyectos, chats, nav, cargarProyectos, irSeccion } from '$lib/estado';

  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { abrirTerminal, seleccionarTerminal, cerrarTerminal } from '$lib/shell/accionesSeccion';
  import { motivoTerminal, proyectoSesion, proyectosConCarpeta } from './terminalVistaModelo';
  import { terminalesUI } from './estado.svelte';
  import { gestoHumano, MAX_TERMINALES, tituloTerminal, type ProveedorTerminal } from './modelo';
  import { crearServicioCuentasAgente, type CuentaCodex } from '$lib/servicios/cuentasCodex';
  let { visible = true, id = 'terminal' }: { visible?: boolean; id?: string } = $props();
  const seccionVisible = getContext<(() => boolean) | undefined>('quimera:seccion-visible');
  const actual = $derived(terminalesUI.solicitudes.find(s => s.clave === id));
  let proyectoId = $state('');
  let proveedor = $state<'' | Exclude<ProveedorTerminal, 'personalizado'>>('');
  let cuenta = $state('');
  let cuentas = $state<CuentaCodex[]>([]);
  let cargando = $state(false);
  let error = $state('');
  let intentoCuentas = $state(0), intentoSesion = $state(0);
  const disponibles = $derived(proyectosConCarpeta(proyectos.lista, chats.contextos));
  const activo = $derived(disponibles.find(item => item.proyecto.id === nav.proyecto));
  const elegido = $derived(disponibles.find(item => item.proyecto.id === (proyectoId || activo?.proyecto.id)));
  const sesiones = $derived(terminalesUI.solicitudes.filter(s => s.solicitud || s.clave !== id));
  const limite = $derived(terminalesUI.solicitudes.length >= MAX_TERMINALES);
  const motivoNueva = $derived(motivoTerminal({
    iniciada: !!actual?.solicitud, limite, preparada: !!actual, hayCarpetas: !!disponibles.length,
    elegida: !!elegido, cargandoPerfiles: cargando, faltaPerfil: !!proveedor && !cuenta,
  }));
  const grupos = $derived(agruparTareas(tareasVisibles()));
  let opcionesAbiertas = $state(false);
  const idMotivo = $props.id();
  const motivoVisible = $derived(motivoNueva.replace('Elige', 'Elegí').replace('abre', 'abrí').replace('Cierra', 'Cerrá').replace('Vincula', 'Vinculá').replace('Espera', 'Esperá').replace('usa', 'usá'));

  const importarSesion = () => import('./TerminalSesion.svelte').catch(e => {
    if (actual) actual.estado = 'Error';
    throw e;
  });
  $effect(() => {
    if (!actual?.solicitud && activo && !proyectoId) proyectoId = activo.proyecto.id;
  });
  $effect(() => {
    void intentoCuentas;
    const elegido = proveedor;
    let vigente = true;
    cuenta = ''; cuentas = []; error = ''; cargando = !!elegido;
    if (elegido) {
      const servicio = crearServicioCuentasAgente(elegido);
      void servicio.listar().then(lista => { if (vigente) { cuentas = lista; cuenta = lista.find(c => c.elegida)?.id ?? lista[0]?.id ?? ''; } })
        .catch(() => { if (vigente) error = 'No se pudieron cargar los perfiles. Volvé a seleccionar el proveedor para reintentar.'; })
        .finally(() => { if (vigente) cargando = false; });
    }
    return () => { vigente = false; };
  });
  function iniciar(evento: Event, item = elegido, conPerfil = true) {
    evento.preventDefault();
    if (!gestoHumano(evento) || !actual || actual.solicitud || !item) return;
    const perfil = conPerfil && proveedor ? cuentas.find(c => c.id === cuenta) : undefined;
    if (conPerfil && proveedor && !perfil) { error = 'Seleccioná un perfil del proveedor.'; return; }
    actual.solicitud = {
      clave: id, repo: item.carpeta, proyectoId: item.proyecto.id,
      ...(proveedor && perfil ? { proveedor, cuenta: perfil.id, nombreCuenta: perfil.nombre } : {}),
    };
    actual.titulo = tituloTerminal(actual.solicitud);
    actual.estado = 'Abriendo';
    error = '';
  }

  function nueva(e: Event, configurar = false) {
    if (!gestoHumano(e) || limite) return;
    try {
        abrirTerminal(!configurar && activo ? { repo: activo.carpeta, proyectoId: activo.proyecto.id } : undefined);
    } catch (e) { error = String(e); }
  }
  function atajo(e: KeyboardEvent) {
    if (!visible || !(seccionVisible?.() ?? true) || e.defaultPrevented || e.repeat || motivoNueva
      || !(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey || e.key !== 'Enter') return;
    if (e.target instanceof HTMLElement && e.target.closest('input, textarea, select, [contenteditable]')) return;
    e.preventDefault();
    if (actual?.solicitud) nueva(e);
    else iniciar(e);
  }
</script>

<svelte:window onkeydown={atajo} />

<section class="terminal-panel" aria-label="Terminales">
  {#if sesiones.length}<header class="sesiones">
      <nav aria-label="Sesiones de terminal" use:navegarFilas>
        {#each sesiones as sesion (sesion.clave)}
          {@const carpeta = sesion.abierta?.carpeta ?? sesion.solicitud?.repo}
          {@const proyecto = proyectoSesion(disponibles, sesion.solicitud?.proyectoId, sesion.solicitud?.repo)}
          <button class="sesion-tab" data-fila aria-current={sesion.clave === id ? 'true' : undefined}
            title={[carpeta, sesion.abierta?.cli ?? sesion.titulo, sesion.abierta?.id].filter(Boolean).join(' · ')}
            onclick={() => seleccionarTerminal(sesion.clave)}>
            <strong>{proyecto?.nombre ?? sesion.titulo}</strong>
            <small class:viva={sesion.estado === 'En ejecución'} class:fallo={sesion.estado === 'Error'}>{sesion.estado}{sesion.solicitud?.proveedor ? ' · ' + sesion.titulo : ''}</small>
          </button>
        {/each}
      </nav>
    <div class="controles">
      <BotonPagina tamano="fila" variante="suave" onclick={e => actual?.solicitud ? nueva(e) : iniciar(e)}
        disabled={!!motivoNueva} aria-describedby={motivoNueva ? idMotivo : undefined} aria-keyshortcuts="Meta+Enter Control+Enter"
        title={limite ? 'Máximo de cuatro terminales' : elegido?.carpeta ?? motivoNueva}>
        <Icono nombre="mas" />Nueva terminal
      </BotonPagina>
      {#if actual?.solicitud && activo}
        <BotonPagina tamano="fila" variante="discreto" disabled={limite} onclick={e => nueva(e, true)}>Configurar otra sesión</BotonPagina>
      {/if}
      <BotonPagina tamano="fila" variante="discreto" disabled={!actual || !sesiones.length} onclick={() => {
        if (!actual?.solicitud || window.confirm('¿Cerrar esta sesión de terminal?')) cerrarTerminal(id);
      }}>Cerrar sesión</BotonPagina>
    </div>
    {#if actual?.solicitud}<details class="ayuda" use:plegable><summary>Ayuda</summary>{@render funcionamiento()}</details>{/if}
  </header>{/if}
  {#if motivoNueva && sesiones.length}<p class="motivo-nueva" id={idMotivo}>{motivoVisible}</p>{/if}
  <div class="detalle">
        {#if actual?.solicitud}
          {#key intentoSesion}
            {#await importarSesion()}
              <CargaEscritorio mensaje="Abriendo terminal…" />
            {:then modulo}
              <modulo.default solicitud={actual.solicitud} visible={visible && (seccionVisible?.() ?? true)}
                alEstado={(estado, abierta) => {
                  if (!actual) return;
                  actual.estado = estado;
                  if (estado === 'Abriendo') actual.abierta = undefined;
                  if (abierta) { actual.abierta = abierta; actual.titulo = abierta.titulo; }
                }} />
            {:catch}
              <VacioPagina frase="No se pudo cargar la terminal">{#snippet accion()}
                <button class="control-vista" onclick={e => {
                  if (!gestoHumano(e) || !actual) return;
                  actual.estado = 'Abriendo';
                  intentoSesion++;
                }}>Reintentar</button>
              {/snippet}</VacioPagina>
            {/await}
          {/key}
          {#if error}<p class="estado-escritorio" role="alert">{error}</p>{/if}
        {:else}
          <PaginaQuimera etiqueta="Nueva terminal">
            {#snippet foco()}<FocoPagina tamano="compacto" titulo="Abrí una terminal" detalle="Elegí el proyecto donde querés trabajar." />{/snippet}
            {#if proyectos.error}
              <div role="alert"><VacioPagina frase={disponibles.length ? 'Proyectos sin actualizar' : 'No se pudieron cargar los proyectos'}>{#snippet accion()}
                <button class="control-vista" onclick={cargarProyectos}>Reintentar</button>
              {/snippet}</VacioPagina><p>{proyectos.error.mensaje}</p></div>
            {/if}
            {#if !proyectos.cargado && !disponibles.length && !proyectos.error}
              <CargaEscritorio mensaje="Cargando proyectos…" />
            {:else if !disponibles.length && !proyectos.error}
              <VacioPagina frase="Hace falta una carpeta local">{#snippet accion()}
                  <button class="control-vista" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</button>
                {/snippet}</VacioPagina>
            {:else if disponibles.length}
              <SeccionPagina titulo="Proyectos con carpeta local">
              <nav class="proyectos" aria-label="Abrir una terminal por proyecto" use:navegarFilas>
                {#each disponibles as item (item.proyecto.id)}
                  {@const lados = ladosDeTareas(grupos.get(item.proyecto.id) ?? [])}
                  {#snippet marca()}
                    {#if lados}<span role="img" aria-label={`Avance del proyecto · ${lados.filter(lado => lado === "lista").length} de ${lados.length} lados listos`}><FiguraProyecto {lados} tamano={42} /></span>{:else}<Icono nombre="portatil" tamano={22} />{/if}
                  {/snippet}
                  {#snippet acciones()}
                    <BotonPagina tamano="fila" variante="discreto" disabled={!actual} onclick={e => iniciar(e, item, false)}>Abrir terminal aquí</BotonPagina>
                  {/snippet}
                  <FilaPagina nombre={item.proyecto.nombre} estado={item.carpeta} {marca} {acciones} urge
                    lectura={`Abrir terminal aquí · ${item.proyecto.nombre}`} disabled={!actual} onclick={e => {
                      const seleccion = window.getSelection();
                      if (seleccion && !seleccion.isCollapsed && e.currentTarget instanceof HTMLElement && seleccion.containsNode(e.currentTarget, true)) return;
                      iniciar(e, item, false);
                    }} />
                {/each}
              </nav></SeccionPagina>
              <details class="opciones" use:plegable bind:open={opcionesAbiertas}>
                <summary>Opciones de sesión <IndicadorDespliegue abierto={opcionesAbiertas} /></summary>
                <form onsubmit={e => iniciar(e)}>
                  <label>Proyecto<select class="control-vista" bind:value={proyectoId} required>
                    <option value="">Seleccioná un proyecto</option>
                    {#each disponibles as item (item.proyecto.id)}<option value={item.proyecto.id}>{item.proyecto.nombre}</option>{/each}
                  </select></label>
                  <label>Proveedor<select class="control-vista" bind:value={proveedor}>
                    <option value="">Shell del proyecto</option><option value="codex">Codex</option><option value="claude">Claude</option>
                  </select></label>
                  {#if proveedor}
                    <label>Perfil<select class="control-vista" bind:value={cuenta} disabled={cargando} required>
                      <option value="">{cargando ? 'Cargando perfiles…' : cuentas.length ? 'Seleccioná un perfil' : 'Sin perfiles disponibles'}</option>
                      {#each cuentas as c (c.id)}<option value={c.id}>{c.nombre}</option>{/each}
                    </select></label>
                    {#if error}<button type="button" class="control-vista" onclick={() => intentoCuentas++}>Reintentar perfiles</button>{/if}
                  {/if}
                  {#if error}<p class="estado-escritorio" role="alert">{error}</p>{/if}
                  {#if !sesiones.length}
                    {#if motivoNueva}<p class="motivo-nueva" id={idMotivo}>{motivoVisible}</p>{/if}
                    <BotonPagina tamano="fila" variante="suave" type="submit" disabled={!!motivoNueva} aria-describedby={motivoNueva ? idMotivo : undefined} aria-keyshortcuts="Meta+Enter Control+Enter">Nueva terminal</BotonPagina>
                  {/if}
                </form>
              </details>
            {/if}
            {@render funcionamiento()}
          </PaginaQuimera>
        {/if}
      </div>
</section>

{#snippet funcionamiento()}
  <div class="atajos" aria-label="Atajos de terminal"><span><kbd>⌘</kbd><kbd>↵</kbd> Nueva terminal</span><span><kbd>↑</kbd><kbd>↓</kbd> Mover por la lista</span><span><kbd>↵</kbd> Abrir selección</span></div>
  <p class="atajos">La sesión se inicia en la carpeta local del proyecto. Las terminales en ejecución siguen activas al cambiar de sección.</p>
{/snippet}

<style>
  .terminal-panel { display:flex; flex-direction:column; height:100%; min-height:0; min-width:0; background:var(--hoy-fondo); font:14px/1.4 var(--sans); container-type:inline-size; }
  .sesiones { display:flex; align-items:center; gap:10px; padding:8px 16px; flex-wrap:wrap; }
  nav[aria-label="Sesiones de terminal"] { display:flex; flex:1; min-width:0; gap:4px; overflow-x:auto; }
  .sesion-tab { display:grid; text-align:start; padding:6px 10px; border-radius:9px; flex:none; max-width:220px; min-width:0; overflow-wrap:anywhere; }
  .sesion-tab:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  .sesion-tab:hover, .sesion-tab[aria-current="true"] { background:var(--hoy-fila); }
  .sesion-tab strong { font-size:15px; }
  .sesion-tab small { font-size:13px; color:var(--txt2); }
  .sesion-tab .viva { color:var(--hoy-verde); }
  .sesion-tab .fallo { color:var(--hoy-rojo-texto); }
  .ayuda[open] { flex-basis:100%; }
  .controles { display:flex; flex-wrap:wrap; align-items:center; gap:4px; margin-inline-start:auto; }
  .detalle { flex:1; min-width:0; min-height:0; display:flex; flex-direction:column; }
  .motivo-nueva { margin:0 16px 6px; color:var(--txt2); font-size:13px; }
  .proyectos :global(small) { user-select:text; }
  .atajos { display:flex; flex-wrap:wrap; gap:8px 14px; color:var(--txt2); font-size:13px; }
  kbd { padding:1px 4px; font-size:13px; color:var(--txt); }
  summary { list-style:none; display:flex; align-items:center; gap:8px; min-height:32px; cursor:pointer; color:var(--txt2); font-size:15px; }
  summary::-webkit-details-marker { display:none; }
  form { display:grid; gap:12px; padding-block:8px; max-width:560px; }
  label { display:grid; gap:4px; color:var(--txt2); font-size:14px; }
  select { width:100%; font-size:14px; }
  button:focus-visible, summary:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
</style>
