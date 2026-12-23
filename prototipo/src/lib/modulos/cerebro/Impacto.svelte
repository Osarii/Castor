<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { onMount } from 'svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { activarImpacto, analizarImpacto, estadoImpacto } from './servicio';
  import { nombreCambio, resumenImpacto, type EstadoImpacto, type InformeImpacto } from './impacto';
  let { repo, controles }: { repo: string; controles?: Snippet } = $props();
  let estado = $state<EstadoImpacto | null>(null);
  let informe = $state<InformeImpacto | null>(null);
  let cambioElegido = $state.raw<InformeImpacto['cambios'][number]>();
  let ocupado = $state(false);
  let error = $state('');
  let montado = true;
  async function ejecutar(operacion: () => Promise<void>) {
    if (ocupado) return;
    ocupado = true; error = '';
    try { await operacion(); }
    catch (e) { if (montado) error = String(e); }
    finally { if (montado) ocupado = false; }
  }
  async function consultar() {
    const nuevo = await estadoImpacto(repo);
    if (montado) estado = nuevo;
  }
  async function activar() {
    const nuevo = await activarImpacto(repo, !estado?.activo);
    if (montado) estado = nuevo;
  }
  async function analizar() {
    if (montado) { informe = null; cambioElegido = undefined; }
    const nuevo = await analizarImpacto(repo);
    if (montado) informe = nuevo;
    if (montado) await consultar();
  }
  onMount(() => { void ejecutar(consultar); return () => { montado = false; }; });
</script>

{#snippet foco()}
  <FocoPagina tamano="compacto" titulo="Impacto"
    detalle={estado ? (estado.activo ? 'Comprueba los cambios de los agentes antes de avanzar o integrar.' : estado.directorio_activo ? 'Podés analizar los cambios manualmente.' : 'Activá el Directorio de código para habilitar esta comprobación.') : 'Identificá los usos afectados por cambios en el código.'}>
    {#snippet acciones()}
      {#if controles}{@render controles()}{/if}
      <BotonPagina tamano="fila" variante="lleno" disabled={ocupado} ocupado={ocupado} textoOcupado="Analizando…" onclick={() => ejecutar(analizar)}>
        Analizar cambios locales
      </BotonPagina>
      {#if estado}
        <BotonPagina tamano="fila" variante="suave" disabled={ocupado || (!estado.directorio_activo && !estado.activo)} onclick={() => ejecutar(activar)}>
          {estado.activo ? 'Pausar comprobación' : 'Activar comprobación'}
        </BotonPagina>
      {/if}
      <BotonPagina tamano="fila" variante="discreto" disabled={ocupado} onclick={() => ejecutar(consultar)}>Actualizar estado</BotonPagina>
    {/snippet}
  </FocoPagina>
{/snippet}

<PaginaQuimera etiqueta="Impacto" {foco}>
  {#if informe}
    <p class="resumen-callado">
      {informe.cambios.length} {informe.cambios.length === 1 ? 'cambio' : 'cambios'} · {informe.archivos_antes} archivos antes · {informe.archivos_despues} ahora · {informe.referencias_sin_resolver} sin resolver · Base <code>{informe.base.slice(0, 12)}</code>
    </p>
  {/if}
  <SeccionPagina titulo="Cambios de impacto" cuenta={informe?.cambios.length}>
    {#if error}
      <div role="alert">
        <VacioPagina frase={`No se pudo comprobar el impacto · ${error}`}>
          {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => ejecutar(estado ? analizar : consultar)}>Reintentar</BotonPagina>{/snippet}
        </VacioPagina>
      </div>
    {:else if ocupado && !informe}
      <CargaEscritorio mensaje="Comprobando impacto…" />
    {:else if !informe || !informe.cambios.length}
      <VacioPagina frase={informe ? resumenImpacto(informe) : 'Analizá los cambios para encontrar sus usos'}>
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" disabled={ocupado} onclick={() => ejecutar(analizar)}>{informe ? 'Volver a analizar' : 'Analizar ahora'}</BotonPagina>{/snippet}
      </VacioPagina>
    {:else}
      <ul use:navegarFilas>
        {#each informe.cambios as cambio}
          <li class="fila-envuelta" class:activa={cambioElegido === cambio}>
            <FilaPagina nombre={nombreCambio(cambio)}
              estado={`${cambio.archivo}${cambio.simbolo ? ` · ${cambio.simbolo}` : ''}`}
              tono={cambio.nivel === 'rompe' ? 'error' : cambio.nivel === 'revisar' ? 'atencion' : 'listo'}
              dato={cambio.nivel === 'rompe' ? 'Crítico' : cambio.nivel === 'revisar' ? 'Revisar' : 'Sin usos'}
              onclick={() => cambioElegido = cambio} />
          </li>
        {/each}
      </ul>
    {/if}
    {#each informe?.hallazgos.filter(h => !h.archivo) ?? [] as h}<p class="resumen-callado" role="status">{h.mensaje}</p>{/each}
  </SeccionPagina>
  {#if cambioElegido}
    <SeccionPagina titulo={`Usos de ${cambioElegido.simbolo || cambioElegido.archivo}`}>
      {#if cambioElegido.usuarios.length}
        <ul class="lista-usos">{#each cambioElegido.usuarios as usuario}<li><code>{usuario}</code></li>{/each}</ul>
      {:else}
        <VacioPagina frase="Este cambio no tiene usos locales identificados">
          {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => cambioElegido = undefined}>Cerrar detalle</BotonPagina>{/snippet}
        </VacioPagina>
      {/if}
    </SeccionPagina>
  {/if}
  <p class="nota-pie">Compara los cambios locales con el commit base sin ejecutar el código.</p>
  {#if informe?.limitaciones.length}
    <ul class="nota-pie">{#each informe.limitaciones as limite}<li>{limite}</li>{/each}</ul>
  {/if}
</PaginaQuimera>

<style>
  .resumen-callado { margin: 0; color: var(--txt2); font-size: 14px; }
  .fila-envuelta { border-radius: 12px; }
  .fila-envuelta.activa :global(.fila-pagina) { background: var(--hoy-fila); }
  .lista-usos { display: grid; gap: 6px; padding: 0; margin: 0; list-style: none; }
  code { font-family: var(--mono); font-size: 13px; overflow-wrap: anywhere; }
  .nota-pie { margin: 8px 0 0; max-width: 65ch; color: var(--txt3); font-size: 13px; }
</style>
