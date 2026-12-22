<script lang="ts">
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { apps, seleccionarCarpeta } from '$lib/servicios/apps';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import { TIPOS_DEPENDENCIAS } from './appsVistaModelo';
  import { plantillaATipoApp, type TipoApp } from './nuevaAppModelo';

  let { herramienta }: { herramienta: 'crear' | 'github' } = $props();

  let tipoCrear = $state('web-servidor');
  let rutaCrear = $state('');
  let plantillaPreparada = $state('');
  let tipoAppPlantilla = $state<TipoApp>('auto');
  let planificarPlantilla = $state(false);
  let autor = $state('');
  let nombre = $state('');
  let rama = $state('HEAD');
  let estado = $state('');
  let error = $state('');
  let exploracion = $state<{
    fuente: string;
    fecha: number | string;
    total: number;
    truncado?: boolean;
    autor: string;
    nombre: string;
    rama: string;
    archivos: { ruta: string; tipo: string; tamano?: number | null }[];
  } | null>(null);
  let archivoRemoto = $state<{ ruta: string; contenido: string } | null>(null);
  let ocupado = $state(false);

  async function operar<T>(fn: () => Promise<T>, exito?: (resultado: T) => string) {
    ocupado = true;
    error = '';
    estado = '';
    try {
      const resultado = await fn();
      if (exito) estado = exito(resultado);
      return resultado;
    } catch (e) {
      error = e instanceof Error ? e.message : typeof e === 'string' ? e : 'No se pudo completar la acción.';
      return null;
    } finally {
      ocupado = false;
    }
  }

  async function elegirCarpetaCrear() {
    error = '';
    try {
      const ruta = await seleccionarCarpeta('Elegí una carpeta vacía para la app');
      if (ruta) rutaCrear = ruta;
    } catch {
      error = 'No se pudo abrir el selector de carpetas.';
    }
  }

  async function prepararPlantilla() {
    if (plantillaPreparada !== rutaCrear) {
      const preparada = await operar(async () => {
        const res = await apps('crear', { tipo: tipoCrear, destino: rutaCrear });
        await servicioObjetivos.prepararCarpeta(rutaCrear);
        return res;
      });
      if (!preparada) return;
      plantillaPreparada = rutaCrear;
    }
    tipoAppPlantilla = plantillaATipoApp(tipoCrear);
    planificarPlantilla = true;
  }

  async function explorar() {
    if (!autor.trim() || !nombre.trim()) return;
    const r = await operar(
      () => apps<NonNullable<typeof exploracion>>('explorar', { autor: autor.trim(), nombre: nombre.trim(), rama: rama.trim() || 'HEAD' }),
      x => x.archivos.length === 1 ? 'GitHub devolvió una entrada.' : `GitHub devolvió ${x.archivos.length} entradas.`,
    );
    if (r) {
      exploracion = r;
      archivoRemoto = null;
    }
  }

  async function leerArchivo(ruta: string) {
    if (!exploracion) return;
    const origen = { autor: exploracion.autor, nombre: exploracion.nombre, rama: exploracion.rama };
    const r = await operar(() => apps<{ ruta: string; contenido: string }>('leer_archivo', { ...origen, ruta }));
    if (r) archivoRemoto = r;
  }
</script>

<section class="panel-herramienta" aria-label={herramienta === 'crear' ? 'Crear desde plantilla' : 'Explorar GitHub'}>
  {#if herramienta === 'crear'}
    <div class="bloque">
      <FocoPagina titulo="Crear desde plantilla" tamano="compacto"
        detalle="Quimera prepara la carpeta y abre la revisión por fases." />
      <label>
        Tipo de plantilla
        <select bind:value={tipoCrear}>
          {#each TIPOS_DEPENDENCIAS as t (t.id)}
            <option value={t.id}>{t.nombre}</option>
          {/each}
        </select>
      </label>
      <div class="fila">
        <label>
          Carpeta vacía de destino
          <input bind:value={rutaCrear} placeholder="Ruta de una carpeta vacía" />
        </label>
        <BotonPagina variante="suave" aria-label="Elegir carpeta de destino" onclick={elegirCarpetaCrear}>Elegir carpeta</BotonPagina>
      </div>
      <div>
        <BotonPagina disabled={ocupado || !rutaCrear.trim()} onclick={prepararPlantilla}>
          Preparar desde plantilla
        </BotonPagina>
      </div>
    </div>
  {:else}
    <div class="bloque">
      <FocoPagina titulo="Explorar GitHub" tamano="compacto"
        detalle="Revisá los archivos de un proyecto público sin descargarlo." />
      <div class="fila">
        <label>Autor<input bind:value={autor} maxlength="39" placeholder="organización" /></label>
        <label>Repositorio<input bind:value={nombre} maxlength="100" placeholder="proyecto" /></label>
        <label>Rama o commit<input bind:value={rama} maxlength="255" /></label>
        <BotonPagina disabled={ocupado || !autor.trim() || !nombre.trim()} onclick={explorar}>Ver archivos</BotonPagina>
      </div>
      {#if exploracion}
        <SeccionPagina titulo="Archivos">
          <p class="meta">
            {exploracion.fuente} · {new Date(Number(exploracion.fecha) * 1000).toLocaleString('es-CR')} ·
            {exploracion.total} {exploracion.total === 1 ? 'entrada' : 'entradas'}{exploracion.truncado ? ' (faltan archivos)' : ''}.
          </p>
          <ul class="arbol">
            {#each exploracion.archivos as archivo (archivo.ruta)}
              <li>
                {#if archivo.tipo === 'blob'}
                  <button type="button" class="ruta" onclick={() => leerArchivo(archivo.ruta)}>{archivo.ruta}</button>
                {:else}
                  <code class="seleccionable">{archivo.ruta}</code>
                {/if}
                <span>{archivo.tipo === 'blob' ? 'Archivo' : archivo.tipo === 'tree' ? 'Carpeta' : archivo.tipo}{archivo.tamano != null ? ` · ${archivo.tamano} bytes` : ''}</span>
              </li>
            {/each}
          </ul>
        </SeccionPagina>
      {/if}
      {#if archivoRemoto}
        <SeccionPagina titulo={archivoRemoto.ruta}>
          <pre class="seleccionable">{archivoRemoto.contenido}</pre>
        </SeccionPagina>
      {/if}
    </div>
  {/if}

  {#if ocupado}<CargaEscritorio mensaje="Procesando solicitud…" />{/if}
  <div aria-live="polite">
    {#if estado}<p class="estado" role="status">{estado}</p>{/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </div>
</section>

{#if planificarPlantilla}
  <NuevaTarea abierto appEscritorio repoInicial={plantillaPreparada} tipoAppInicial={tipoAppPlantilla} alCerrar={() => (planificarPlantilla = false)} />
{/if}

<style>
  .panel-herramienta, .bloque { display:grid; gap:20px; max-width:760px; min-width:0; }
  .panel-herramienta { overflow-wrap:anywhere; }
  p { margin:0; font-size:14px; color:var(--txt2); line-height:1.45; }
  .meta { margin-bottom:12px; font-variant-numeric:tabular-nums; }
  label { display:grid; gap:6px; min-width:0; font-size:14px; font-weight:600; }
  input, select {
    box-sizing:border-box;
    min-width:0;
    width:100%;
    min-height:42px;
    padding:8px 12px;
    border:0;
    border-radius:var(--r-control);
    background:var(--hoy-suave);
    color:var(--txt);
    font:inherit;
  }
  :is(input, select, .ruta):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .fila { display:flex; flex-wrap:wrap; gap:12px; align-items:flex-end; }
  .fila label { flex:1 1 9rem; }
  .arbol { margin:0; padding:0; list-style:none; max-height:18rem; overflow:auto; }
  .arbol li { display:flex; flex-wrap:wrap; justify-content:space-between; gap:4px 12px; padding-block:6px; font-size:14px; }
  .arbol span { color:var(--txt2); font-variant-numeric:tabular-nums; }
  .ruta { text-align:start; padding:0; color:var(--hoy-titulo); text-decoration:underline; overflow-wrap:anywhere; }
  pre { margin:0; max-height:18rem; overflow:auto; font:13px/1.45 var(--mono); white-space:pre-wrap; overflow-wrap:anywhere; }
  .error { color:var(--hoy-rojo-texto); }
</style>
