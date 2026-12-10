<script lang="ts">
  import { activarDesdeTexto } from '$lib/ui/tarjetaAccion';
  import { escalonarTarjetas } from '$lib/ui/movimiento/vista.svelte';

  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { relleno, superficieTarjeta } from '$lib/ui/movimiento';
  import Icono from '$lib/ui/Icono.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { getContext } from 'svelte';
  import { proyectos, chats, nav, cargarProyectos, irSeccion } from '$lib/estado';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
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
  const idMotivo = $props.id();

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
        .catch(() => { if (vigente) error = 'No se pudieron cargar los perfiles. Vuelve a seleccionar el proveedor para reintentar.'; })
        .finally(() => { if (vigente) cargando = false; });
    }
    return () => { vigente = false; };
  });
  function iniciar(evento: Event, item = elegido, conPerfil = true) {
    evento.preventDefault();
    if (!gestoHumano(evento) || !actual || actual.solicitud || !item) return;
    const perfil = conPerfil && proveedor ? cuentas.find(c => c.id === cuenta) : undefined;
    if (conPerfil && proveedor && !perfil) { error = 'Selecciona un perfil del proveedor.'; return; }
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

<section class="panel-aplicacion vista-escritorio" aria-label="Terminales"
  use:escalonarTarjetas={{ pantalla: 'terminal', lista: !!actual?.solicitud || proyectos.cargado, visible: visible && (seccionVisible?.() ?? true) }}>
  <PaginaHerramienta sinEntrada titulo="Terminales" llenar={!!actual?.solicitud} expandir={!actual?.solicitud}>
    {#snippet principal()}
    {#if actual?.solicitud}
      <button class="control-vista primaria-vista" use:relleno onclick={e => nueva(e)} disabled={!!motivoNueva} aria-describedby={motivoNueva ? idMotivo : undefined} aria-keyshortcuts="Meta+Enter Control+Enter"
        title={limite ? 'Máximo de cuatro terminales' : activo?.carpeta}>
        <Icono nombre="mas" /><EtiquetaRodante>Nueva terminal</EtiquetaRodante>
      </button>
    {:else}
      <button class="control-vista primaria-vista" type="button" onclick={e => iniciar(e)} use:relleno disabled={!!motivoNueva} aria-describedby={motivoNueva ? idMotivo : undefined} aria-keyshortcuts="Meta+Enter Control+Enter" title={elegido?.carpeta ?? motivoNueva}>
        <Icono nombre="mas" /><EtiquetaRodante>Nueva terminal</EtiquetaRodante>
      </button>
    {/if}
    {/snippet}
    {#snippet secundarias()}
      {#if actual?.solicitud && activo}
        <button class="control-vista" data-cierra-popover disabled={limite} onclick={e => nueva(e, true)}>
          <Icono nombre="ajustes" />Configurar otra sesión
        </button>
      {/if}
      <button class="control-vista" data-cierra-popover disabled={!actual || !sesiones.length} onclick={() => {
        if (!actual?.solicitud || window.confirm('¿Cerrar esta sesión de terminal?')) cerrarTerminal(id);
      }}>Cerrar sesión</button>
    {/snippet}
    {#if motivoNueva}<p class="motivo-nueva" id={idMotivo}>{motivoNueva}</p>{/if}
    <div class="terminales" class:operativa={!!actual?.solicitud} class:con-sesiones={!!sesiones.length}>
      {#if sesiones.length}
        <aside class="sesiones">
          <Tarjeta titulo="Sesiones">
            <nav aria-label="Sesiones de terminal" use:navegarFilas>
              {#each sesiones as sesion (sesion.clave)}
                {@const carpeta = sesion.abierta?.carpeta ?? sesion.solicitud?.repo}
                {@const proyecto = proyectoSesion(disponibles, sesion.solicitud?.proyectoId, sesion.solicitud?.repo)}
                <button class="fila-escritorio seleccion-suave" data-fila data-entrada-tarjeta aria-current={sesion.clave === id ? 'true' : undefined}
                  onclick={() => seleccionarTerminal(sesion.clave)}>
                  <Icono nombre="portatil" />
                  <span class="fila-principal">
                    <strong title={proyecto?.nombre}>{proyecto?.nombre ?? sesion.titulo}</strong>
                    {#if carpeta}<small title={carpeta}>{carpeta}</small>{/if}
                    {#if sesion.solicitud}<small title={sesion.abierta?.cli ?? sesion.titulo}>Shell{sesion.solicitud.proveedor ? ` · ${sesion.titulo}` : ''}</small>{/if}
                    <small>{sesion.estado}</small>
                  </span>
                  {#if sesion.abierta?.id}<code title={sesion.abierta.id}>{sesion.abierta.id.slice(0, 8)}</code>{/if}
                </button>
              {/each}
            </nav>
          </Tarjeta>
          {#if actual?.solicitud}{@render funcionamiento()}{/if}
        </aside>
      {/if}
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
              <EstadoVacio tipo="error" titulo="No se pudo cargar la terminal">
                <button class="control-vista" onclick={e => {
                  if (!gestoHumano(e) || !actual) return;
                  actual.estado = 'Abriendo';
                  intentoSesion++;
                }}>Reintentar</button>
              </EstadoVacio>
            {/await}
          {/key}
          {#if error}<p class="estado-escritorio" role="alert">{error}</p>{/if}
        {:else}
          <div class="configuracion">
            {#if proyectos.error}
              <Tarjeta><EstadoVacio tipo="error" titulo={disponibles.length ? 'Proyectos sin actualizar' : 'No se pudieron cargar los proyectos'} detalle={proyectos.error.mensaje}>
                <button class="control-vista" onclick={cargarProyectos}>Reintentar</button>
              </EstadoVacio></Tarjeta>
            {/if}
            {#if !proyectos.cargado && !disponibles.length && !proyectos.error}
              <Tarjeta><CargaEscritorio mensaje="Cargando proyectos…" /></Tarjeta>
            {:else if !disponibles.length && !proyectos.error}
              <Tarjeta>
                <EstadoVacio icono="maletin" titulo="Hace falta una carpeta local">
                  <button class="control-vista" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</button>
                </EstadoVacio>
              </Tarjeta>
            {:else if disponibles.length}
              <h2>Proyectos con carpeta local</h2>
              <nav class="proyectos" aria-label="Abrir una terminal por proyecto" use:navegarFilas>
                {#each disponibles as item (item.proyecto.id)}
                  <article class="proyecto tarjeta-accion" data-entrada-tarjeta use:superficieTarjeta use:activarDesdeTexto>
                    <Icono nombre="portatil" tamano={20} />
                    <span class="identidad"><strong>{item.proyecto.nombre}</strong><small class="seleccionable">{item.carpeta}</small></span>
                    <button class="control-vista abrir-tarjeta" data-fila aria-label={`Abrir terminal aquí · ${item.proyecto.nombre}`}
                      disabled={!actual} onclick={e => iniciar(e, item, false)}>Abrir terminal aquí<span class="flecha-tarjeta" aria-hidden="true">↗</span></button>
                  </article>
                {/each}
              </nav>
              <details class="opciones" use:plegable>
                <summary>Opciones de sesión</summary>
                <form onsubmit={e => iniciar(e)}>
                  <label>Proyecto<select class="control-vista" bind:value={proyectoId} required>
                    <option value="">Selecciona un proyecto</option>
                    {#each disponibles as item (item.proyecto.id)}<option value={item.proyecto.id}>{item.proyecto.nombre}</option>{/each}
                  </select></label>
                  <label>Proveedor<select class="control-vista" bind:value={proveedor}>
                    <option value="">Shell del proyecto</option><option value="codex">Codex</option><option value="claude">Claude</option>
                  </select></label>
                  {#if proveedor}
                    <label>Perfil<select class="control-vista" bind:value={cuenta} disabled={cargando} required>
                      <option value="">{cargando ? 'Cargando perfiles…' : cuentas.length ? 'Selecciona un perfil' : 'Sin perfiles disponibles'}</option>
                      {#each cuentas as c (c.id)}<option value={c.id}>{c.nombre}</option>{/each}
                    </select></label>
                    {#if error}<button type="button" class="control-vista" onclick={() => intentoCuentas++}>Reintentar perfiles</button>{/if}
                  {/if}
                  {#if error}<p class="estado-escritorio" role="alert">{error}</p>{/if}
                </form>
              </details>
            {/if}
            {@render funcionamiento()}
          </div>
        {/if}
      </div>
    </div>
  </PaginaHerramienta>
</section>

{#snippet funcionamiento()}
  <div class="atajos" aria-label="Atajos de terminal"><span><kbd>⌘</kbd><kbd>↵</kbd> Nueva terminal</span><span><kbd>↑</kbd><kbd>↓</kbd> Mover por la lista</span><span><kbd>↵</kbd> Abrir selección</span></div>
  <ComoFunciona discreta>
    <p>La sesión se inicia en la carpeta local del proyecto. Las terminales en ejecución siguen activas al cambiar de sección.</p>
  </ComoFunciona>
{/snippet}

<style>
  .detalle { min-width:0; min-height:0; display:flex; flex-direction:column; }
  .terminales { display:grid; gap:14px; min-height:0; }
  .terminales.con-sesiones { grid-template-columns:minmax(150px, 225px) minmax(0, 1fr); }
  .terminales.operativa { overflow:hidden; }
  .sesiones,.configuracion { display:grid; align-content:start; gap:14px; min-height:0; min-width:0; }
  .sesiones { overflow:auto; }
  @container aplicacion (max-width:520px) {
    .terminales.con-sesiones { grid-template-columns:minmax(0,1fr); }
    .terminales.operativa.con-sesiones { grid-template-rows:minmax(0, 9rem) minmax(0, 1fr); }
  }
  .fila-principal { display:grid; gap:2px; }
  .fila-principal :is(strong,small) { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .sesiones .fila-escritorio { align-items:flex-start; }
  h2 { margin:0; color:var(--txt2); font-size:var(--f-vista); }
  .proyectos,.identidad { display:grid; gap:5px; }
  .proyecto { display:grid; grid-template-columns:auto minmax(0,1fr) auto; align-items:center; gap:8px; padding:8px; border:1px solid var(--linea); border-top-color:var(--borde-superior-tarjeta); border-radius:var(--r-md); }
  .identidad { gap:2px; overflow-wrap:anywhere; }
  .identidad small,.motivo-nueva,.atajos { color:var(--txt2); font-size:var(--f-sec); }
  .motivo-nueva { margin:0; }
  .atajos { display:flex; flex-wrap:wrap; gap:8px 14px; }
  kbd { padding:1px 4px; border:1px solid var(--linea2); border-radius:4px; background:var(--campo); color:var(--txt); }
  @container aplicacion (max-width:440px) { .proyecto button { grid-column:2; justify-self:start; } }
  .opciones { margin-top:12px; border-top:1px solid var(--linea); }
  summary { min-height:32px; align-content:center; cursor:default; color:var(--txt2); }
  form { display:grid; gap:8px; padding-block:8px; }
  label { display:grid; gap:4px; color:var(--txt2); font-size:var(--f-sec); }
  select { width:100%; }
</style>
