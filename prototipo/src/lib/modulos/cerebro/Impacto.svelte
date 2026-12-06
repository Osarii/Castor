<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { onMount } from 'svelte';
  import { relleno } from '$lib/ui/movimiento';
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

<PaginaHerramienta titulo="Impacto" descripcion="Identifica los usos afectados por cambios en el código." {controles} {ocupado}>
  {#snippet principal()}
    <button class="b primaria-vista" use:relleno disabled={ocupado} onclick={() => ejecutar(analizar)}>Analizar cambios locales</button>
  {/snippet}
  {#snippet secundarias()}
    <button class="b control-vista" data-cierra-popover disabled={ocupado} onclick={() => ejecutar(consultar)}>Actualizar estado</button>
  {/snippet}
  {#snippet tarjetaEstado()}
    {#if estado}
      <TarjetaEstado nombre="Comprobación automática" activo={estado.activo}
        deshabilitado={ocupado || (!estado.directorio_activo && !estado.activo)}
        detalle={estado.activo ? 'Comprueba los cambios de los agentes antes de avanzar o integrar.' : estado.directorio_activo ? 'Puedes analizar los cambios manualmente.' : 'Activa el Directorio de código para habilitar esta comprobación.'}
        revision={informe ? `Último análisis local · ${informe.base.slice(0, 12)}` : undefined}
        alternar={() => ejecutar(activar)} />
    {/if}
  {/snippet}
  {#snippet metricas()}
    <TarjetaMetrica etiqueta="Cambios" valor={informe?.cambios.length} />
    <TarjetaMetrica etiqueta="Archivos antes" valor={informe?.archivos_antes} />
    <TarjetaMetrica etiqueta="Archivos ahora" valor={informe?.archivos_despues} />
    <TarjetaMetrica etiqueta="Referencias sin resolver" valor={informe?.referencias_sin_resolver} />
  {/snippet}
  <Tarjeta titulo="Cambios de impacto">
    {#if error}
      <EstadoVacio tipo="error" titulo="No se pudo comprobar el impacto" detalle={error}>
        <button class="b control-vista" onclick={() => ejecutar(estado ? analizar : consultar)}>Reintentar</button>
      </EstadoVacio>
    {:else if ocupado && !informe}
      <EstadoVacio tipo="cargando" titulo="Comprobando impacto…" />
    {:else if !informe || !informe.cambios.length}
      <EstadoVacio icono={informe ? 'check' : 'onda'} titulo={informe ? resumenImpacto(informe) : 'Analiza los cambios para encontrar sus usos'}>
        <button class="b control-vista" disabled={ocupado} onclick={() => ejecutar(analizar)}>{informe ? 'Volver a analizar' : 'Analizar ahora'}</button>
      </EstadoVacio>
    {:else}
      <ul use:navegarFilas>
        {#each informe.cambios as cambio}
          <li><button class="b fila-escritorio" data-fila aria-current={cambioElegido === cambio ? 'true' : undefined} onclick={() => cambioElegido = cambio}>
            <span class="fila-principal"><strong>{nombreCambio(cambio)}</strong><small>{cambio.archivo}{cambio.simbolo ? ` · ${cambio.simbolo}` : ''}</small></span>
            <span data-nivel={cambio.nivel}>{cambio.nivel === 'rompe' ? 'Crítico' : cambio.nivel === 'revisar' ? 'Revisar' : 'Sin usos identificados'}</span>
          </button></li>
        {/each}
      </ul>
    {/if}
    {#each informe?.hallazgos.filter(h => !h.archivo) ?? [] as h}<p role="status">{h.mensaje}</p>{/each}
  </Tarjeta>
  {#if cambioElegido}
    <Tarjeta titulo={`Usos de ${cambioElegido.simbolo || cambioElegido.archivo}`}>
      {#if cambioElegido.usuarios.length}
        <ul>{#each cambioElegido.usuarios as usuario}<li><code>{usuario}</code></li>{/each}</ul>
      {:else}
        <EstadoVacio icono="nodo" titulo="Este cambio no tiene usos locales identificados">
          <button class="b control-vista" onclick={() => cambioElegido = undefined}>Cerrar detalle</button>
        </EstadoVacio>
      {/if}
    </Tarjeta>
  {/if}
  <ComoFunciona>
    <p>Compara los cambios locales con el commit base y busca consumidores de archivos y símbolos borrados o de firmas modificadas. Las dependencias externas pueden aparecer como referencias sin resolver.</p>
    <p>Hasta 256 archivos por árbol, 64 KiB por archivo, 4 MiB de fuentes por árbol y 8 segundos. Muestra hasta 256 cambios y 16 consumidores por cambio. El análisis es local y no ejecuta el código.</p>
    {#if informe?.limitaciones.length}<ul>{#each informe.limitaciones as limite}<li>{limite}</li>{/each}</ul>{/if}
  </ComoFunciona>
</PaginaHerramienta>

<style>
  li + li { border-top:1px solid var(--linea); }
  small { display:block; }
  [data-nivel] { font-size:var(--f-sec); }
  [data-nivel='rompe'] { color:var(--rojo); }
  [data-nivel='revisar'] { color:var(--atn); }
</style>
