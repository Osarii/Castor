<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { cargarProyectos, cargarReuniones, propuesta, reuniones } from '$lib/estado';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { servicios } from '$lib/servicios';
  import { alternarMovimiento, duraciones, relleno } from '$lib/ui/movimiento';
  import BarraPestanas from '$lib/ui/BarraPestanas.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { plegable } from '$lib/ui/transicion';
  import Propuesta from '../propuesta/Propuesta.svelte';
  import Conversacion from '../transcripciones/Conversacion.svelte';
  import { resumirContradicciones } from '../transcripciones/contradicciones';
  import { etiquetasPunto, mapearDetalleReunion } from './reunionesModelo';

  import { resumirReuniones } from '$lib/ui/pagina/metricasHerramientasModelo';

  type Detalle = ReturnType<typeof mapearDetalleReunion>;
  let seleccion = $state<string>();
  let pestana = $state<'transcripcion' | 'puntos'>('transcripcion');
  let conPuntero = $state(false);
  let detalle = $state<Promise<Detalle>>();
  let marcas = $state.raw<Record<string, string>>({});
  let guardando = $state(false);
  let errorAccion = $state('');
  const resumen = $derived(resumirReuniones(reuniones.lista));
  const sesion = $derived(reuniones.lista.find(r => r.id && r.id === seleccion) ?? reuniones.lista[0]);
  const propuestaEnFicha = $derived(!!sesion?.id && propuesta.datos?.proyecto.sesion_id === sesion.id);
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  const opciones = [{ id: 'transcripcion', titulo: 'Transcripción' }, { id: 'puntos', titulo: 'Puntos extraídos' }] as const;

  onMount(() => { if (!reuniones.cargado && !reuniones.cargando) void cargarReuniones(); });
  $effect(() => {
    void authFde.usuario;
    marcas = {};
    seleccion = undefined;
  });
  $effect(() => {
    const id = sesion?.id;
    void authFde.usuario;
    untrack(() => consultar(id));
  });

  function consultar(id?: string) {
    const usuario = authFde.usuario;
    detalle = id ? invoke<Parameters<typeof mapearDetalleReunion>[0]>('obtener_transcripcion', { id })
      .then(mapearDetalleReunion).then(datos => {
        if (datos.marca && usuario === authFde.usuario && sesion?.id === id) marcas = { ...marcas, [id]: datos.marca };
        return datos;
      }) : undefined;
  }

  async function actualizar() {
    const anterior = sesion?.id;
    if (await cargarReuniones() && sesion?.id === anterior) consultar(anterior);
  }

  function elegir(id: string | undefined, puntero: boolean) {
    seleccion = id;
    conPuntero = puntero;
    errorAccion = '';
  }

  function abrirProyecto(id: string) {

    navegacionPrincipal.irProyecto(id);
  }

  async function crearProyecto(id: string) {
    if (guardando) return;
    guardando = true;
    errorAccion = '';
    const usuario = authFde.usuario;
    try {
      await servicios.aceptarSesion(id);
      if (usuario !== authFde.usuario) return;
      await Promise.all([cargarProyectos(), cargarReuniones()]);
      if (usuario === authFde.usuario && sesion?.id === id) consultar(id);
    } catch {
      if (usuario === authFde.usuario && sesion?.id === id) errorAccion = 'No se pudo crear el proyecto. Puedes volver a intentar.';
    } finally { guardando = false; }
  }

</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Reuniones">
  <PaginaHerramienta titulo="Transcripciones" ocupado={reuniones.cargando} expandir>
    {#snippet principal()}
      <button class="control-vista primaria-vista" use:relleno disabled={reuniones.cargando} onclick={actualizar}>
        <Icono nombre="girando" /><EtiquetaRodante>{reuniones.error ? 'Reintentar' : 'Actualizar'}</EtiquetaRodante>
      </button>
    {/snippet}
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Reuniones" valor={reuniones.cargado ? resumen.total : undefined} />
      <TarjetaMetrica etiqueta="Clientes" valor={reuniones.cargado ? resumen.clientes : undefined} />
      <TarjetaMetrica etiqueta="Registros consultables" valor={reuniones.cargado ? resumen.consultables : undefined} />
    {/snippet}
    {#if propuesta.datos && !propuestaEnFicha}<Tarjeta><Propuesta /></Tarjeta>{/if}
    {#if reuniones.error}
      <Tarjeta>
        <EstadoVacio tipo="error" titulo={reuniones.lista.length ? 'Reuniones sin actualizar' : 'No se pudieron cargar las reuniones'}
          detalle={reuniones.error.mensaje}>
          <button class="control-vista" onclick={actualizar} disabled={reuniones.cargando}>Reintentar</button>
        </EstadoVacio>
      </Tarjeta>
    {/if}
    {#if sesion}
      <div class="columnas-herramienta">
        <Tarjeta titulo="Reuniones registradas">
          <nav aria-label="Reuniones registradas" use:navegarFilas>
            {#each reuniones.lista as reunion, i (reunion.id ?? i)}
              <button class="fila-escritorio reunion" data-fila disabled={!reunion.id}
                aria-current={reunion === sesion ? 'true' : undefined} onclick={e => elegir(reunion.id, e.detail > 0)}>
                <Icono nombre="video" />
                <span class="fila-principal"><strong>{reunion.cliente}</strong><small>{reunion.cuando} · {reunion.hora}</small></span>
                {#if reunion.id}<code title={reunion.id}>{reunion.id.slice(0, 8)}</code>{/if}
                <small class="marca" title={reunion.id && marcas[reunion.id] ? 'Última marca transcrita' : 'Duración sin registrar'}>{reunion.id && marcas[reunion.id] || '—'}</small>
              </button>
            {/each}
          </nav>
        </Tarjeta>
        <Tarjeta>
        {#key sesion.id}
          <div in:alternarMovimiento={fundido}>
            <header class="ficha">
              <div><h3>{sesion.cliente}</h3><p>{sesion.cuando} · {sesion.hora} · {sesion.detalle}</p></div>
              {#if detalle}
                {#await detalle then datos}
                  {#if datos.proyectoId}
                    {@const id = datos.proyectoId}
                    <button class="control-vista" onclick={() => abrirProyecto(id)}>Abrir proyecto</button>
                  {:else if sesion.id && datos.estado === 'pendiente' && propuesta.datos?.proyecto.sesion_id !== sesion.id}
                    {@const id = sesion.id}
                    <button class="control-vista" disabled={guardando} onclick={() => crearProyecto(id)}>{guardando ? 'Creando…' : 'Crear proyecto'}</button>
                  {/if}
                {:catch}{/await}
              {/if}
            </header>
            {#if errorAccion}<p class="estado-escritorio" role="alert">{errorAccion}</p>{/if}
            {#if detalle}
              {#await detalle}
                <CargaEscritorio mensaje="Cargando el detalle de la reunión…" />
              {:then datos}
                <p>{datos.marca ? `Última marca transcrita a los ${datos.marca}` : 'Duración sin registrar'}</p>
                <BarraPestanas etiqueta="Detalle de la reunión" filas={opciones} activa={pestana}
                  seleccionar={id => { pestana = id === 'puntos' ? 'puntos' : 'transcripcion'; }} />
                {#if pestana === 'transcripcion'}
                  {#if datos.turnos.length}
                    {@const { choques, etiqueta } = resumirContradicciones(datos.turnos)}
                    {#if choques.length}
                      <details use:plegable>
                        <summary>Contradicciones · {etiqueta}</summary>
                        <ul class="puntos">
                          {#each choques as turno}
                            <li><small>{turno.t}</small>{turno.texto}</li>
                          {/each}
                        </ul>
                      </details>
                    {:else}<p>{etiqueta}</p>{/if}
                    <Conversacion turnos={datos.turnos} />
                  {:else}<EstadoVacio icono="chat" titulo="Sin turnos transcritos"><button class="control-vista" onclick={() => consultar(sesion?.id)}>Volver a consultar</button></EstadoVacio>{/if}
                {:else}
                  {#if datos.puntos.length}
                    <ul class="puntos">
                      {#each datos.puntos as punto}
                        <li><small>{etiquetasPunto[punto.tipo] ?? punto.tipo}</small><strong>{punto.texto}</strong>
                          {#if punto.pregunta}<p>{punto.pregunta}</p>{/if}
                        </li>
                      {/each}
                    </ul>
                  {:else}<EstadoVacio icono="notas" titulo="Sin puntos extraídos"><button class="control-vista" onclick={() => pestana = 'transcripcion'}>Ver transcripción</button></EstadoVacio>{/if}
                {/if}
                {#if propuestaEnFicha}<Propuesta />{/if}
              {:catch}
                <EstadoVacio tipo="error" titulo="No se pudo cargar el detalle de la reunión">
                  <button class="control-vista" onclick={() => consultar(sesion?.id)}>Reintentar</button>
                </EstadoVacio>
              {/await}
            {:else}<EstadoVacio icono="chat" titulo="Esta reunión no tiene una transcripción disponible"><button class="control-vista" onclick={actualizar}>Actualizar</button></EstadoVacio>{/if}
          </div>
        {/key}
        </Tarjeta>
      </div>
    {:else if !reuniones.error}
      <Tarjeta>
        {#if reuniones.cargando || !reuniones.cargado}
          <CargaEscritorio mensaje="Cargando reuniones…" />
        {:else}
          <EstadoVacio icono="video" titulo="Todavía no hay reuniones">
            <button class="control-vista" onclick={actualizar}>Actualizar</button>
          </EstadoVacio>
        {/if}
      </Tarjeta>
    {/if}
    <ComoFunciona>
      <p>Las reuniones aparecen cuando se recibe su transcripción. La última marca indica hasta dónde hay texto con hora registrada.</p>
      <p>Desde la ficha puedes consultar los puntos extraídos y abrir o crear el proyecto vinculado cuando esté disponible.</p>
    </ComoFunciona>
  </PaginaHerramienta>
</section>

<style>
  .reunion { padding-block:3px; }
  .reunion .fila-principal { display:grid; gap:2px; }
  .reunion strong { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .marca,.reunion small { font-variant-numeric:tabular-nums; }
  .ficha { display:flex; align-items:start; justify-content:space-between; gap:6px 12px; flex-wrap:wrap; }
  h3,p { margin:0; overflow-wrap:anywhere; }
  p { color:var(--txt2); font-size:var(--f-sec); margin:4px 0; }
  .puntos { list-style:none; margin:0 0 12px; padding:0; }
  .puntos li { display:grid; gap:3px; padding:8px 0; border-bottom:1px solid var(--linea); overflow-wrap:anywhere; }
  .puntos small { color:var(--txt2); }
</style>
