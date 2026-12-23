<script lang="ts">
  import { getContext, onMount, tick, untrack } from 'svelte';
  import { nav, proyectos } from '$lib/estado';
  import { crearServicioCuentasAgente, type CuentaCodex } from '$lib/servicios/cuentasCodex';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { automatizaciones } from './estado';
  import { motor } from './motor/estado';
  import { editarEntrada, nuevaEntrada, type Automatizacion, type EntradaAutomatizacion } from './motor/modelo';
  import ListaAutomatizaciones from './ListaAutomatizaciones.svelte';
  import EditorAutomatizacion from './EditorAutomatizacion.svelte';
  import CorridasAutomatizacion from './CorridasAutomatizacion.svelte';
  import RecordatoriosAnteriores from './RecordatoriosAnteriores.svelte';
  import EsperaAprobacion from './EsperaAprobacion.svelte';
  import './automatizaciones.css';

  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  let filtro = $state('');
  let consulta = $state('');
  let leyendo = $state(true);
  let errorLectura = $state('');
  let errorHistorial = $state('');
  let cuentas = $state<CuentaCodex[]>([]);
  let errorCuentas = $state('');
  let cargandoCuentas = $state(false);
  let borrador = $state<EntradaAutomatizacion | null>(null);
  let ocupado = $state(false);
  let error = $state('');
  let claveEditor = $state(0);
  let guardado = $state(false);
  let nueva = $state<HTMLButtonElement>();
  let filas = $state<HTMLElement>();
  let inspector = $state<HTMLElement>();
  let inicioCorridas = $state<HTMLElement>();
  let focusNombre = $state(false);
  const activa = $derived($motor.lista.find(a => a.id === borrador?.id));
  const porProyecto = $derived($motor.lista.filter(a => !filtro || a.proyecto_id === filtro));
  const resultados = $derived(porProyecto.filter(a => a.nombre.toLocaleLowerCase('es-CR').includes(consulta.trim().toLocaleLowerCase('es-CR'))));

  $effect(() => {
    if (!visible()) return;
    const contexto = nav.automatizaciones;
    untrack(() => {
      if (contexto?.filtrar) {
        filtro = contexto.proyecto;
        consulta = '';
        if (borrador?.proyecto_id !== filtro) borrador = null;
      }
    });
  });

  async function cargar() {
    leyendo = true;
    errorLectura = '';
    errorHistorial = '';
    try {
      await motor.cargar();
    } catch (e) { errorLectura = String(e); }
    finally { leyendo = false; }
    const ids = $motor.lista.map(a => a.id);
    const lecturas = await Promise.allSettled(ids.map(id => motor.cargarCorridas(id)));
    const fallo = lecturas.find(r => r.status === 'rejected');
    if (fallo?.status === 'rejected') errorHistorial = String(fallo.reason);
  }

  async function cargarCuentas() {
    if (cargandoCuentas) return;
    cargandoCuentas = true;
    errorCuentas = '';
    try {
      cuentas = await crearServicioCuentasAgente('codex').listar();
      const elegida = cuentas.find(c => c.elegida)?.id;
      if (elegida && borrador?.id === null) {
        for (const paso of borrador.pasos) if (paso.tipo === 'agente' && paso.cuenta === null) paso.cuenta = elegida;
      }
    } catch (e) { errorCuentas = String(e); }
    finally { cargandoCuentas = false; }
  }

  function empezar(plantilla = false) {
    const destino = filtro || nav.automatizaciones?.proyecto || nav.proyecto || '';
    const proyecto = proyectos.lista.some(p => p.id === destino) ? destino : proyectos.lista.length === 1 ? proyectos.lista[0].id : '';
    preparar(nuevaEntrada(proyecto, cuentas.find(c => c.elegida)?.id ?? null, plantilla), true);
  }

  function preparar(entrada: EntradaAutomatizacion, enfocar: boolean) {
    if (ocupado) return;
    error = '';
    guardado = false;
    focusNombre = enfocar;
    borrador = entrada;
    claveEditor++;
    if (!cuentas.length && !errorCuentas) void cargarCuentas();
    if (!enfocar) inspector?.scrollTo({ top: 0 });
  }

  function abrir(a: Automatizacion) {
    if (a.id !== borrador?.id) preparar(editarEntrada(a), false);
  }

  async function cerrar() {
    if (ocupado) return;
    const id = borrador?.id;
    borrador = null;
    await tick();
    const fila = [...filas?.querySelectorAll<HTMLButtonElement>('[data-automatizacion]') ?? []].find(f => f.dataset.automatizacion === id);
    (fila ?? nueva)?.focus();
  }

  function escapeInspector(nodo: HTMLElement) {
    const tecla = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || e.defaultPrevented || ocupado) return;
      e.preventDefault();
      e.stopPropagation();
      void cerrar();
    };
    nodo.addEventListener('keydown', tecla);
    return { destroy: () => nodo.removeEventListener('keydown', tecla) };
  }

  async function accion(f: () => Promise<void>) {
    if (ocupado) return;
    ocupado = true;
    error = '';
    guardado = false;
    try { await f(); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; }
  }

  function guardar() {
    if (!borrador) return;
    const entrada = $state.snapshot(borrador);
    void accion(async () => {
      const a = await motor.guardar(entrada);
      borrador = editarEntrada(a);
      if (filtro && filtro !== a.proyecto_id) filtro = a.proyecto_id;
      if (consulta && !a.nombre.toLocaleLowerCase('es-CR').includes(consulta.trim().toLocaleLowerCase('es-CR'))) consulta = '';
      guardado = true;
    });
  }

  onMount(() => { void cargar(); void cargarCuentas(); });
</script>

<section class="auto-vista vista-escritorio" aria-label="Automatizaciones">
  <BarraHerramientas titulo="Automatizaciones">
    <input type="search" class="control-vista buscar" aria-label="Buscar automatizaciones" placeholder="Buscar" bind:value={consulta} />
    <select class="control-vista filtro" aria-label="Filtrar por proyecto" bind:value={filtro}
      onchange={() => { if (filtro && borrador?.proyecto_id !== filtro && !ocupado) borrador = null; }}>
      <option value="">Todos los proyectos</option>
      {#if filtro && !proyectos.lista.some(p => p.id === filtro)}<option value={filtro}>Proyecto no disponible</option>{/if}
      {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
    </select>
    {#if borrador}
      <button class="control-vista" disabled={leyendo || ocupado} bind:this={nueva} onclick={() => empezar()}>Nueva automatización</button>
    {:else}
      <button class="control-vista primaria-vista" use:relleno disabled={leyendo} bind:this={nueva} onclick={() => empezar()}>
        <Icono nombre="mas" />Nueva automatización
      </button>
    {/if}
  </BarraHerramientas>

  <div class="division" class:con-inspector={borrador}>
    <aside class="desplazable-vista lista" aria-label="Lista por proyecto" aria-busy={leyendo}>
      {#if leyendo && !$motor.lista.length}<p class="auto-meta mensaje-lista" role="status">Consultando automatizaciones…</p>{/if}
      {#if errorLectura || errorHistorial}
        <div class="mensaje-lista">
          <p class="auto-error seleccionable" role="alert">{errorLectura || errorHistorial}</p>
          <button class="control-vista" disabled={leyendo} onclick={cargar}>Reintentar</button>
        </div>
      {/if}
      {#if $motor.errorEscucha}
        <div class="mensaje-lista">
          <p class="auto-error seleccionable" role="alert">Sin actualizaciones en vivo. {$motor.errorEscucha}</p>
          <button class="control-vista" onclick={() => void motor.iniciar().then(cargar).catch(() => {})}>Restablecer conexión</button>
        </div>
      {/if}
      <EsperaAprobacion solicitudes={Object.values($motor.corridas).flat().flatMap(c => c.estado === "espera_aprobacion" && c.solicitud ? [c.solicitud] : [])} />
      <ListaAutomatizaciones lista={resultados} proyectos={proyectos.lista} corridas={$motor.corridas} seleccion={borrador?.id ?? null}
        bind:elemento={filas} {abrir} />
      {#if !leyendo && !errorLectura && !resultados.length}
        <div class="mensaje-lista">
          {#if consulta && porProyecto.length}
            <p class="auto-meta">No se encontraron automatizaciones.</p>
          {:else}
            <p>Programa a Codex para leer una carpeta y guardar un resumen en Quimera.</p>
            <button class="control-vista" disabled={ocupado} onclick={() => empezar(true)}>Usar plantilla «Resumen semanal de facturas»</button>
          {/if}
        </div>
      {/if}
      <RecordatoriosAnteriores />
    </aside>
    {#if borrador}
      <section class="desplazable-vista inspector" aria-label="Inspector de automatización" bind:this={inspector} use:escapeInspector>
        <header class="cabecera-inspector">
          <h3>{activa?.nombre ?? 'Nueva automatización'}</h3>
          {#if guardado}<span class="auto-meta" role="status">Guardada</span>{/if}
          <button class="control-vista" disabled={ocupado} onclick={cerrar}>Cerrar inspector</button>
        </header>
        {#if errorCuentas}
          <div class="auto-bloque">
            <p class="auto-error seleccionable" role="alert">{errorCuentas}</p>
            <button class="control-vista" onclick={cargarCuentas}>Reintentar cuentas</button>
          </div>
        {/if}
        {#key claveEditor}
          <EditorAutomatizacion bind:borrador automatizacion={activa} proyectos={proyectos.lista} {cuentas} {ocupado} {error} {focusNombre}
            {guardar} ejecutar={() => activa && accion(async () => {
              await motor.ejecutar(activa!.id);
              inicioCorridas?.scrollIntoView({ block: 'nearest' });
            })}
            pausar={() => activa && accion(async () => {
              const a = await motor.pausar(activa!.id, !activa!.pausada);
              if (borrador) borrador.pausada = a.pausada;
            })}
            borrar={() => activa && accion(async () => {
              await motor.borrar(activa!.id);
              borrador = null;
              await tick();
              nueva?.focus();
            })} />
        {/key}
        {#if activa}
          {#key activa.id}<div bind:this={inicioCorridas}><CorridasAutomatizacion id={activa.id} visible={visible()} /></div>{/key}
        {/if}
      </section>
    {/if}
  </div>
</section>

<style>
  .auto-vista { height:100%; min-height:0; display:flex; flex-direction:column; overflow:hidden; container-type:inline-size; }
  .division { flex:1; min-height:0; display:grid; grid-template-columns:minmax(0,1fr); grid-template-rows:minmax(0,1fr); }
  .lista,.inspector { overscroll-behavior:contain; }
  .con-inspector { grid-template-columns:minmax(185px, 1fr) minmax(275px, 1.5fr); }
  .inspector { border-inline-start:1px solid var(--linea); background:var(--panel); scroll-padding-top:46px; }
  .cabecera-inspector {
    display:flex; flex-wrap:wrap; gap:8px; align-items:center; min-height:42px; padding:5px 12px;
    position:sticky; top:0; z-index:1; background:var(--panel); border-bottom:1px solid var(--linea);
  }
  .cabecera-inspector h3 { flex:1; min-width:0; overflow-wrap:anywhere; margin:0; font-size:15px; }
  .mensaje-lista { padding:8px 12px; margin:0; }
  .mensaje-lista p { margin:0 0 6px; }
  .mensaje-lista button { white-space:normal; text-align:start; }
  .filtro { max-width:150px; }
  .buscar { max-width:100px; min-width:60px; }
  @container (max-width:485px) {
    .con-inspector { grid-template-columns:minmax(0,1fr); grid-template-rows:minmax(0, 31%) minmax(0,1fr); }
    .inspector { border-inline-start:0; border-top:1px solid var(--linea); }
  }
</style>
