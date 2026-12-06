<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { cargarProyectos, cargarReuniones, propuesta, reuniones } from '$lib/estado';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { servicios } from '$lib/servicios';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';
  import BarraPestanas from '$lib/ui/BarraPestanas.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { plegable } from '$lib/ui/transicion';
  import Propuesta from '../propuesta/Propuesta.svelte';
  import Conversacion from '../transcripciones/Conversacion.svelte';
  import { resumirContradicciones } from '../transcripciones/contradicciones';
  import { etiquetasPunto, mapearDetalleReunion } from './reunionesModelo';

  type Detalle = ReturnType<typeof mapearDetalleReunion>;
  let seleccion = $state<string>();
  let pestana = $state<'transcripcion' | 'puntos'>('transcripcion');
  let conPuntero = $state(false);
  let detalle = $state<Promise<Detalle>>();
  let marcas = $state.raw<Record<string, string>>({});
  let guardando = $state(false);
  let errorAccion = $state('');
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
  import { numeroCR } from '$lib/shell/navegacionModelo';
</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Reuniones">
  <BarraHerramientas titulo="Reuniones" subtitulo={reuniones.cargado ? `${numeroCR.format(reuniones.lista.length)} reuniones · ${numeroCR.format(new Set(reuniones.lista.map(r => r.cliente)).size)} clientes` : undefined}>
    <button class="control-vista" disabled={reuniones.cargando} onclick={async () => {
      const anterior = sesion?.id;
      if (await cargarReuniones() && sesion?.id === anterior) consultar(anterior);
    }}><Icono nombre="girando" />{reuniones.error ? 'Reintentar' : 'Actualizar'}</button>
  </BarraHerramientas>

  {#if propuesta.datos && !propuestaEnFicha}
    <Propuesta />
  {/if}
  {#if reuniones.error}
    <p class="estado-escritorio" role="alert">No se pudieron actualizar las reuniones.{reuniones.lista.length ? ' Se muestran las últimas reuniones disponibles.' : ' Revisa la conexión con el servidor local.'}</p>
  {/if}
  <div class="division-escritorio" data-momento-contenido>
    <aside class="lateral-escritorio" aria-label="Reuniones registradas" use:navegarFilas>
      <h3 class="titulo-lista-escritorio">Reuniones · {numeroCR.format(reuniones.lista.length)}</h3>
      {#if reuniones.cargando && !reuniones.lista.length}<CargaEscritorio mensaje="Cargando reuniones…" />{/if}
      {#each reuniones.lista as reunion, i (reunion.id ?? i)}
        <button class="fila-escritorio reunion" data-fila disabled={!reunion.id}
          aria-current={reunion === sesion ? 'true' : undefined} onclick={e => elegir(reunion.id, e.detail > 0)}>
          <Icono nombre="video" />
          <span class="fila-principal"><strong>{reunion.cliente}</strong><small>{reunion.cuando} · {reunion.hora}</small></span>
          {#if reunion.id}<code title={reunion.id}>{reunion.id.slice(0, 8)}</code>{/if}
          <small class="marca" title={reunion.id && marcas[reunion.id] ? 'Última marca transcrita' : 'Duración sin registrar'}>{reunion.id && marcas[reunion.id] || '—'}</small>
        </button>
      {/each}
    </aside>
    <div class="inspector-escritorio">
      {#if sesion}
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
                  {:else}<EstadoVacio icono="chat" titulo="Sin turnos transcritos" />{/if}
                {:else}
                  {#if datos.puntos.length}
                    <ul class="puntos">
                      {#each datos.puntos as punto}
                        <li><small>{etiquetasPunto[punto.tipo] ?? punto.tipo}</small><strong>{punto.texto}</strong>
                          {#if punto.pregunta}<p>{punto.pregunta}</p>{/if}
                        </li>
                      {/each}
                    </ul>
                  {:else}<EstadoVacio icono="notas" titulo="Sin puntos extraídos" />{/if}
                {/if}
                {#if propuestaEnFicha}<Propuesta />{/if}
              {:catch}
                <EstadoVacio tipo="error" titulo="No se pudo cargar el detalle de la reunión">
                  <button class="control-vista" onclick={() => consultar(sesion?.id)}>Reintentar</button>
                </EstadoVacio>
              {/await}
            {:else}<EstadoVacio icono="chat" titulo="Esta reunión no tiene una transcripción disponible" />{/if}
          </div>
        {/key}
      {:else if reuniones.cargado && !reuniones.cargando && !reuniones.error}
        <EstadoVacio icono="video" titulo="Todavía no hay reuniones" detalle="Las llamadas aparecen aquí cuando el bot de reuniones envía la transcripción. Si ya lo hizo, usa Actualizar." />
      {/if}
    </div>
  </div>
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
