<script lang="ts">
  import {
    abrirTrabajo, avisos, conteoAvisosPendientes, irVistaTrabajos, resumenTrabajos, trabajoReciente, trabajos,
  } from '$lib/estado';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import { etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';

  let { enLinea, cargando, cargandoEquipos, errorMoviles, reintentar, abrirLista }: {
    enLinea: boolean; cargando: boolean; cargandoEquipos: boolean; errorMoviles: string;
    reintentar: () => Promise<void>; abrirLista: (e: MouseEvent) => void;
  } = $props();

  const cifras = $derived(resumenTrabajos());
  const pendientes = $derived(conteoAvisosPendientes());
  const reciente = $derived(trabajoReciente());
  const telefonos = $derived(authFde.dispositivosReales);
</script>

<PaginaHerramienta ocupado={cargando || cargandoEquipos}>
  {#snippet tarjetaEstado()}
    <TarjetaEstado activo={telefonos.length > 0}
      nombre={telefonos.length === 1 ? 'Teléfono vinculado' : telefonos.length > 1 ? 'Teléfonos vinculados'
        : cargandoEquipos ? 'Consultando teléfonos…' : errorMoviles ? 'Estado del teléfono sin actualizar' : 'Sin teléfono vinculado'}
      detalle={telefonos.length ? telefonos.map(t => t.nombre).join(' · ') : 'Vincula Quimera móvil para recibir avisos de tus trabajos.'}>
      {#snippet accion()}
        <button class="control-vista" onclick={() => irVistaTrabajos('vincular')}><Icono nombre="qr" />Vincular por QR</button>
      {/snippet}
    </TarjetaEstado>
  {/snippet}
  {#snippet metricas()}
    <button class="metrica" onclick={abrirLista}><TarjetaMetrica etiqueta="Activos" valor={trabajos.cargado ? cifras.activos : null} detalle="Incluye los que esperan" /></button>
    <button class="metrica" onclick={() => irVistaTrabajos('avisos')}><TarjetaMetrica etiqueta="Esperando" valor={trabajos.cargado ? cifras.esperando : null} /></button>
    <button class="metrica" onclick={abrirLista}><TarjetaMetrica etiqueta="Terminados" valor={trabajos.cargado ? cifras.terminados : null} /></button>
  {/snippet}

  {#if !enLinea || trabajos.error || errorMoviles}
    <Tarjeta><EstadoVacio tipo="error" titulo={enLinea ? 'Datos sin actualizar' : 'Sin conexión al servidor de trabajos'}
      detalle={trabajos.error || (enLinea ? errorMoviles : 'Puedes consultar los datos cargados en solo lectura.')}>
      <button class="control-vista" disabled={cargando || cargandoEquipos} onclick={reintentar}>Reintentar</button>
    </EstadoVacio></Tarjeta>
  {/if}

  <div class="resumen">
    <Tarjeta titulo="Últimos avisos">
      {#if avisos.lista.length}
        <ul>
          {#each avisos.lista.slice(0, 5) as aviso (aviso.id)}
            <li><div><strong>{aviso.titulo}</strong>{#if aviso.detalle}<small>{aviso.detalle}</small>{/if}</div>
              <small>{aviso.resuelto ? 'Resuelto' : 'Pendiente'} · {aviso.cuando}</small></li>
          {/each}
        </ul>
        {#if avisos.error}<p class="error" role="alert">{avisos.error} · Sin actualizar</p>{/if}
        <button class="control-vista enlace" onclick={() => irVistaTrabajos('avisos')}>Ver avisos{pendientes ? ` · ${pendientes} pendientes` : ''}</button>
      {:else if avisos.error}
        <EstadoVacio tipo="error" titulo="No se pudieron consultar los avisos" detalle={avisos.error}>
          <button class="control-vista" disabled={cargando} onclick={reintentar}>Reintentar</button>
        </EstadoVacio>
      {:else if cargando && !avisos.cargado}
        <EstadoVacio tipo="cargando" titulo="Cargando avisos…" />
      {:else}
        <EstadoVacio icono="campana" titulo="Todavía no hay avisos">
          <button class="control-vista" onclick={() => irVistaTrabajos('avisos')}>Abrir avisos</button>
        </EstadoVacio>
      {/if}
    </Tarjeta>
    <Tarjeta titulo="Trabajo reciente">
      {#if reciente}
        <button class="fila-escritorio" onclick={() => abrirTrabajo(reciente.id)}>
          <span class="datos fila-principal"><strong>{reciente.titulo}</strong>
            <small>{etiquetaEstadoTrabajo(reciente.estadoDb ?? reciente.estado)} · {reciente.empresario.nombre}</small>
            {#if reciente.ultimoEvento}<small>{reciente.ultimoEvento}</small>{/if}
          </span><Icono nombre="sig" />
        </button>
      {:else if cargando && !trabajos.cargado}
        <EstadoVacio tipo="cargando" titulo="Cargando trabajos…" />
      {:else}
        <EstadoVacio icono="maletin" titulo="Sin trabajos recientes">
          <button class="control-vista" onclick={abrirLista}>Ver trabajos</button>
        </EstadoVacio>
      {/if}
    </Tarjeta>
  </div>
  <button class="control-vista enlace" onclick={() => irVistaTrabajos('privacidad')}><Icono nombre="candado" />Privacidad</button>
</PaginaHerramienta>

<style>
  .datos { display:grid; gap:3px; flex:1; min-width:0; }
  p { margin:0; }
  p,small { color:var(--txt2); font-size:var(--f-sec); }
  .error { color:var(--error); }
  .metrica { min-width:0; text-align:start; border-radius:12px; }
  .metrica :global(dl) { height:100%; }
  .metrica:hover :global(dl) { background:var(--hover); }
  .resumen { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%, 19rem),1fr)); gap:14px; }
  ul { list-style:none; margin:0; padding:0; }
  li { display:flex; align-items:baseline; justify-content:space-between; flex-wrap:wrap; gap:4px 12px; padding:7px 0; }
  li + li { border-top:1px solid var(--linea); }
  li > div { display:grid; gap:2px; min-width:0; overflow-wrap:anywhere; }
  .enlace { justify-self:start; }
</style>
