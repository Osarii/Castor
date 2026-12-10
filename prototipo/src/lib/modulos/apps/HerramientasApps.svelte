<script lang="ts">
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
      const ruta = await seleccionarCarpeta('Elige una carpeta vacía para la app');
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
      x => `Se leyeron ${x.archivos.length} rutas desde GitHub.`,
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
      <h2>Crear desde plantilla</h2>
      <p>Quimera prepara la carpeta con la plantilla y abre la revisión por fases.</p>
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
        <button type="button" class="control-vista" aria-label="Elegir carpeta de destino" onclick={elegirCarpetaCrear}>Elegir carpeta</button>
      </div>
      <div>
        <button type="button" class="control-vista" disabled={ocupado || !rutaCrear.trim()} onclick={prepararPlantilla}>
          Preparar desde plantilla
        </button>
      </div>
    </div>
  {:else}
    <div class="bloque">
      <h2>Explorar GitHub sin descargar</h2>
      <p>Lee el árbol de un repositorio público y revisa sus archivos como texto.</p>
      <div class="fila">
        <label>Autor<input bind:value={autor} maxlength="39" placeholder="organización" /></label>
        <label>Repositorio<input bind:value={nombre} maxlength="100" placeholder="proyecto" /></label>
        <label>Rama o commit<input bind:value={rama} maxlength="255" /></label>
        <button type="button" class="control-vista" disabled={ocupado || !autor.trim() || !nombre.trim()} onclick={explorar}>Leer árbol</button>
      </div>
      {#if exploracion}
        <p class="meta">
          Fuente: {exploracion.fuente} · {new Date(Number(exploracion.fecha) * 1000).toLocaleString('es-CR')} · {exploracion.total} rutas{exploracion.truncado ? ' (resultado truncado)' : ''}.
        </p>
        <ul class="arbol">
          {#each exploracion.archivos as archivo (archivo.ruta)}
            <li>
              {#if archivo.tipo === 'blob'}
                <button type="button" class="ruta" onclick={() => leerArchivo(archivo.ruta)}>{archivo.ruta}</button>
              {:else}
                <code class="seleccionable">{archivo.ruta}</code>
              {/if}
              <span>{archivo.tipo}{archivo.tamano != null ? ` · ${archivo.tamano} bytes` : ''}</span>
            </li>
          {/each}
        </ul>
      {/if}
      {#if archivoRemoto}
        <h3>Archivo público: {archivoRemoto.ruta}</h3>
        <pre class="seleccionable">{archivoRemoto.contenido}</pre>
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
  .panel-herramienta {
    display: grid;
    gap: 12px;
    padding: 16px 20px;
    max-width: 760px;
    min-width: 0;
  }

  .bloque {
    display: grid;
    gap: 12px;
    min-width: 0;
  }

  h2, h3, p {
    margin: 0;
  }

  h2 {
    font-size: 15px;
    font-weight: 600;
    color: var(--txt);
  }

  h3 {
    font-size: 13px;
    font-weight: 600;
    color: var(--txt);
  }

  p {
    font-size: 13px;
    color: var(--txt2);
    line-height: 1.45;
  }

  .meta {
    font-size: 12px;
    color: var(--txt3);
    font-variant-numeric: tabular-nums;
  }

  label {
    display: grid;
    gap: 4px;
    min-width: 0;
    font-size: 12px;
    color: var(--txt2);
  }

  input, select {
    min-width: 0;
    width: 100%;
  }

  .fila {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: flex-end;
  }

  .fila label {
    flex: 1 1 12rem;
  }

  .arbol {
    margin: 0;
    padding: 0;
    list-style: none;
    max-height: 18rem;
    overflow: auto;
    border-top: 1px solid var(--linea);
  }

  .arbol li {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 5px 0;
    border-bottom: 1px solid var(--linea);
    font-size: 12px;
  }

  .arbol span {
    color: var(--txt3);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .ruta {
    text-align: start;
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--pri-t);
    text-decoration: underline;
    cursor: default;
    overflow-wrap: anywhere;
  }

  pre {
    margin: 0;
    padding: 10px;
    max-height: 18rem;
    overflow: auto;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--fondo);
    font-family: var(--mono);
    font-size: 12px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .estado {
    font-size: 12px;
    color: var(--txt2);
  }

  .error {
    font-size: 12px;
    color: var(--rojo);
  }
</style>
