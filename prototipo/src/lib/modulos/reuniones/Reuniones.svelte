<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { cargarProyectos, cargarReuniones, propuesta, reuniones } from '$lib/estado';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { servicios } from '$lib/servicios';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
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
  let contradiccionesAbiertas = $state(false);
  const resumen = $derived(resumirReuniones(reuniones.lista));
  const sesion = $derived(reuniones.lista.find(r => r.id && r.id === seleccion) ?? reuniones.lista[0]);
  const propuestaEnFicha = $derived(!!sesion?.id && propuesta.datos?.proyecto.sesion_id === sesion.id);
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };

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
    contradiccionesAbiertas = false;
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
      if (usuario === authFde.usuario && sesion?.id === id) errorAccion = 'No se pudo crear el proyecto. Podés volver a intentar.';
    } finally { guardando = false; }
  }
</script>

<section class="panel-aplicacion reuniones-pagina" aria-label="Reuniones">
  <BarraHerramientas titulo="Transcripciones" />
  <div class="herramientas-reuniones">
    {#if reuniones.cargado}
      <p class="resumen-callado">
        {resumen.total} {resumen.total === 1 ? 'reunión' : 'reuniones'} · {resumen.clientes} {resumen.clientes === 1 ? 'cliente' : 'clientes'} · {resumen.consultables} consultables
      </p>
    {/if}
    <BotonPagina tamano="fila" variante="discreto" disabled={reuniones.cargando}
      ocupado={reuniones.cargando} textoOcupado="Actualizando…" onclick={actualizar}>
      {reuniones.error ? 'Reintentar' : 'Actualizar'}
    </BotonPagina>
  </div>

  {#if propuesta.datos && !propuestaEnFicha}
    <div class="propuesta-suelta"><Propuesta /></div>
  {/if}

  {#if reuniones.error}
    <div class="aviso-pagina" role="alert">
      <VacioPagina frase={`${reuniones.lista.length ? 'Reuniones sin actualizar' : 'No se pudieron cargar las reuniones'} · ${reuniones.error.mensaje}`}>
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={actualizar} disabled={reuniones.cargando}>Reintentar</BotonPagina>{/snippet}
      </VacioPagina>
    </div>
  {/if}

  {#if sesion}
    <div class="reuniones-layout">
      <aside class="lista-reuniones" aria-label="Reuniones registradas">
        <nav aria-label="Reuniones registradas" use:navegarFilas>
          {#each reuniones.lista as reunion, i (reunion.id ?? i)}
            <button type="button" class="fila-reunion" data-fila disabled={!reunion.id}
              aria-current={reunion === sesion ? 'true' : undefined}
              onclick={e => elegir(reunion.id, e.detail > 0)}>
              <strong>{reunion.cliente}</strong>
              <span class="meta-reunion">
                <span>{reunion.cuando} · {reunion.hora}</span>
                {#if reunion.id && marcas[reunion.id]}
                  <span class="marca-duracion">{marcas[reunion.id]}</span>
                {/if}
              </span>
            </button>
          {/each}
        </nav>
      </aside>

      <main class="documento-reunion" aria-label={`Transcripción de ${sesion.cliente}`}>
        {#key sesion.id}
          <article class="documento" in:alternarMovimiento={fundido}>
            <header class="cabecera-doc">
              <div class="titular-doc">
                <h1>{sesion.cliente}</h1>
                <p class="fecha-doc">{[sesion.cuando, sesion.hora, sesion.detalle].filter(Boolean).join(' · ')}</p>
              </div>
              <div class="acciones-doc">
                {#if detalle}
                  {#await detalle then datos}
                    {#if datos.proyectoId}
                      {@const id = datos.proyectoId}
                      <BotonPagina tamano="fila" variante="suave" onclick={() => abrirProyecto(id)}>Abrir proyecto</BotonPagina>
                    {:else if sesion.id && datos.estado === 'pendiente' && propuesta.datos?.proyecto.sesion_id !== sesion.id}
                      {@const id = sesion.id}
                      <BotonPagina tamano="fila" variante="lleno" disabled={guardando} ocupado={guardando} textoOcupado="Creando…" onclick={() => crearProyecto(id)}>Crear proyecto</BotonPagina>
                    {/if}
                  {:catch}{/await}
                {/if}
              </div>
            </header>

            {#if errorAccion}<p class="error-inline" role="alert">{errorAccion}</p>{/if}

            {#if detalle}
              {#await detalle}
                <CargaEscritorio mensaje="Cargando el detalle de la reunión…" />
              {:then datos}
                <p class="nota-marca">{datos.marca ? `Última marca transcrita a los ${datos.marca}` : 'Duración sin registrar'}</p>

                <div class="tabs-doc" role="tablist" aria-label="Detalle de la reunión">
                  <button type="button" role="tab" aria-selected={pestana === 'transcripcion'} class:activa={pestana === 'transcripcion'}
                    onclick={() => pestana = 'transcripcion'}>Transcripción</button>
                  <button type="button" role="tab" aria-selected={pestana === 'puntos'} class:activa={pestana === 'puntos'}
                    onclick={() => pestana = 'puntos'}>Puntos extraídos{datos.puntos.length ? ` (${datos.puntos.length})` : ''}</button>
                </div>

                {#if pestana === 'transcripcion'}
                  {#if datos.turnos.length}
                    {@const { choques, etiqueta } = resumirContradicciones(datos.turnos)}
                    {#if choques.length}
                      <SeccionPagina titulo={`Contradicciones · ${etiqueta}`} plegable bind:abierta={contradiccionesAbiertas}>
                        <ul class="lista-puntos">
                          {#each choques as turno}
                            <li><span class="etiqueta-punto">{turno.t}</span><span>{turno.texto}</span></li>
                          {/each}
                        </ul>
                      </SeccionPagina>
                    {:else}
                      <p class="nota-callada">{etiqueta}</p>
                    {/if}
                    <Conversacion turnos={datos.turnos} />
                  {:else}
                    <VacioPagina frase="Sin turnos transcritos">
                      {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => consultar(sesion?.id)}>Volver a consultar</BotonPagina>{/snippet}
                    </VacioPagina>
                  {/if}
                {:else}
                  {#if datos.puntos.length}
                    <ul class="lista-puntos">
                      {#each datos.puntos as punto}
                        <li>
                          <span class="etiqueta-punto">{etiquetasPunto[punto.tipo] ?? punto.tipo}</span>
                          <strong>{punto.texto}</strong>
                          {#if punto.pregunta}<p>{punto.pregunta}</p>{/if}
                        </li>
                      {/each}
                    </ul>
                  {:else}
                    <VacioPagina frase="Sin puntos extraídos">
                      {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => pestana = 'transcripcion'}>Ver transcripción</BotonPagina>{/snippet}
                    </VacioPagina>
                  {/if}
                {/if}
                {#if propuestaEnFicha}<div class="propuesta-ficha"><Propuesta /></div>{/if}
              {:catch}
                <div role="alert">
                  <VacioPagina frase="No se pudo cargar el detalle de la reunión">
                    {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => consultar(sesion?.id)}>Reintentar</BotonPagina>{/snippet}
                  </VacioPagina>
                </div>
              {/await}
            {:else}
              <VacioPagina frase="Esta reunión no tiene una transcripción disponible">
                {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={actualizar}>Actualizar</BotonPagina>{/snippet}
              </VacioPagina>
            {/if}
          </article>
        {/key}
      </main>
    </div>
  {:else if !reuniones.error}
    <PaginaQuimera etiqueta="Reuniones">
      {#if reuniones.cargando || !reuniones.cargado}
        <CargaEscritorio mensaje="Cargando reuniones…" />
      {:else}
        <VacioPagina frase="Todavía no hay reuniones">
          {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={actualizar}>Actualizar</BotonPagina>{/snippet}
        </VacioPagina>
      {/if}
    </PaginaQuimera>
  {/if}
</section>

<style>
  .reuniones-pagina {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--hoy-fondo);
    color: var(--txt);
    font: 14px/1.45 var(--sans);
    container-type: inline-size;
  }
  .herramientas-reuniones {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 14px;
    padding: 8px clamp(20px, 4cqi, 48px);
    border-bottom: 1px solid var(--linea);
  }
  .resumen-callado { margin: 0; color: var(--txt2); font-size: 14px; }
  .aviso-pagina, .propuesta-suelta { padding: 12px clamp(20px, 4cqi, 48px) 0; }
  .reuniones-layout {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(220px, 280px) minmax(0, 1fr);
    min-height: 0;
    min-width: 0;
  }
  .lista-reuniones {
    min-width: 0;
    overflow: auto;
    padding: 14px 12px;
    border-inline-end: 1px solid var(--linea);
  }
  .lista-reuniones nav { display: grid; gap: 2px; }
  .fila-reunion {
    display: grid;
    gap: 3px;
    width: 100%;
    padding: 10px 12px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: var(--txt);
    text-align: start;
  }
  .fila-reunion:hover:not(:disabled) { background: var(--hoy-fila); }
  .fila-reunion[aria-current='true'] { background: var(--hoy-suave); }
  .fila-reunion:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: -2px; }
  .fila-reunion:disabled { opacity: 0.55; }
  .fila-reunion strong { font-size: 15px; font-weight: 600; color: var(--hoy-titulo); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .meta-reunion { display: flex; justify-content: space-between; gap: 8px; color: var(--txt2); font-size: 13px; font-variant-numeric: tabular-nums; }
  .marca-duracion { color: var(--txt3); font-family: var(--mono); }
  .documento-reunion { min-width: 0; overflow: auto; padding: clamp(20px, 3cqi, 40px) clamp(24px, 5cqi, 64px); }
  .documento { display: grid; gap: 18px; max-width: 780px; }
  .cabecera-doc { display: flex; flex-wrap: wrap; align-items: flex-start; justify-content: space-between; gap: 12px 20px; }
  .titular-doc { min-width: 0; display: grid; gap: 6px; }
  .titular-doc h1 {
    margin: 0;
    color: var(--hoy-titulo);
    font: 700 clamp(30px, 4.6cqi, 52px)/1.04 var(--titulo);
    letter-spacing: -0.03em;
    overflow-wrap: anywhere;
  }
  .fecha-doc { margin: 0; color: var(--txt2); font-size: 15px; }
  .nota-marca, .nota-callada { margin: 0; color: var(--txt2); font-size: 13px; }
  :is(.propuesta-ficha, .propuesta-suelta) :global(.propuesta button.b) {
    min-height: 34px;
    padding: 6px 15px;
    border: 0;
    border-radius: 17px;
    background: var(--hoy-suave);
    color: var(--hoy-titulo);
    box-shadow: none;
  }
  :is(.propuesta-ficha, .propuesta-suelta) :global(.propuesta button.b.primario) {
    background: var(--hoy-lleno);
    color: var(--hoy-sobre-lleno);
  }
  :is(.propuesta-ficha, .propuesta-suelta) :global(.propuesta button.b:focus-visible) {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }
  .error-inline { margin: 0; color: var(--hoy-rojo-texto); font-size: 14px; }
  .tabs-doc { display: flex; flex-wrap: wrap; gap: 6px; padding-bottom: 6px; border-bottom: 1px solid var(--linea); }
  .tabs-doc button {
    min-height: 36px;
    padding: 6px 14px;
    border: 0;
    border-radius: 17px;
    background: transparent;
    color: var(--txt2);
    font: 500 14px var(--sans);
  }
  .tabs-doc button:hover { background: var(--hoy-fila); color: var(--txt); }
  .tabs-doc button.activa { background: var(--hoy-suave); color: var(--hoy-titulo); font-weight: 600; }
  .tabs-doc button:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .lista-puntos { display: grid; gap: 14px; margin: 0; padding: 0; list-style: none; }
  .lista-puntos li { display: grid; gap: 4px; padding-bottom: 12px; border-bottom: 1px solid var(--linea); overflow-wrap: anywhere; }
  .etiqueta-punto { color: var(--txt2); font-size: 13px; font-weight: 500; }
  .lista-puntos strong { color: var(--txt); font-size: 16px; font-weight: 600; }
  .lista-puntos p { margin: 0; color: var(--txt2); font-size: 14px; line-height: 1.5; }
  .propuesta-ficha { padding-top: 12px; }
  :is(.propuesta-ficha, .propuesta-suelta) :global(.propuesta.tarjeta) {
    padding-inline: 0;
    border: 0;
    background: transparent;
    box-shadow: none;
    backdrop-filter: none;
  }
  @container (max-width: 720px) {
    .reuniones-layout { grid-template-columns: minmax(0, 1fr); }
    .lista-reuniones { max-height: 220px; border-inline-end: 0; border-bottom: 1px solid var(--linea); }
  }
</style>
