<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { preparacionProyecto, type EstadoPreparacion } from '$lib/servicios/preparacion';
  import { apps } from '$lib/servicios/apps';
  import { copiar } from '$lib/shell/menuEntidad';
  import {
    formatearComando,
    formatearComandosPreparacion,
    textoConfirmacionEjecucion,
    type ManifiestoBase,
  } from './appsVistaModelo';
  import { previewApp } from './preview.svelte';

  type AccionEjecucion = 'probar' | 'probar_tests' | 'preparar';

  let {
    repo,
    solicitudPrueba = 0,
    revision = '',
    alCambiarManifiesto,
  }: {
    repo: string;
    solicitudPrueba?: number;
    revision?: string;
    alCambiarManifiesto?: (disponible: boolean, tipo?: string) => void;
  } = $props();

  let manifiesto = $state<ManifiestoBase | null>(null);
  let preparacionAprobada = $state<EstadoPreparacion | null>(null);
  let cargandoManifiesto = $state(false);
  let sinManifiesto = $state(false);
  let confirmando = $state<AccionEjecucion | null>(null);
  let ocupado = $state(false);
  let estado = $state('');
  let error = $state('');
  let salida = $state<string[]>([]);
  let corrida = $state<string | null>(null);
  let avisoCopia = $state('');

  let montado = false;
  let arrancando = false;
  let ultimaSolicitud = 0;
  const terminadasAlArrancar = new Set<string>();

  const comandoArrancar = $derived(manifiesto ? formatearComando(manifiesto.manifiesto.arrancar.argv) : '');
  const comandoTests = $derived(manifiesto ? formatearComando(manifiesto.manifiesto.probar) : '');
  const comandoPreparar = $derived(preparacionAprobada ? preparacionAprobada.preparacion.join(' · ') : manifiesto ? formatearComandosPreparacion(manifiesto.manifiesto.preparar) : '');

  function comandoDe(accion: AccionEjecucion): string {
    if (accion === 'probar') return comandoArrancar;
    if (accion === 'probar_tests') return comandoTests;
    return comandoPreparar;
  }

  function textoConfirmar(accion: AccionEjecucion, redApp: boolean): string {
    const comando = comandoDe(accion);
    if (accion === 'preparar' && preparacionAprobada?.red === false) {
      return `Se ejecutará \`${comando}\` en aislamiento, sin red`;
    }
    return textoConfirmacionEjecucion(accion, comando, redApp);
  }

  function etiquetaConfirmar(accion: AccionEjecucion): string {
    if (accion === 'probar') return 'Probar';
    if (accion === 'probar_tests') return 'Ejecutar pruebas';
    return 'Preparar';
  }

  $effect(() => {
    const ruta = repo.trim();
    void revision;
    manifiesto = null;
    preparacionAprobada = null;
    sinManifiesto = false;
    confirmando = null;
    estado = '';
    error = '';
    salida = [];
    if (!ruta) {
      alCambiarManifiesto?.(false);
      return;
    }
    let vigente = true;
    cargandoManifiesto = true;
    void apps<ManifiestoBase>('manifiesto', { repo: ruta })
      .then(resultado => {
        if (!vigente) return;
        manifiesto = resultado;
        sinManifiesto = false;
        alCambiarManifiesto?.(true, resultado.manifiesto.tipo);
        void preparacionProyecto.estado(ruta, resultado.base_commit).then(estado => {
          if (vigente && estado.presente && estado.aprobado) preparacionAprobada = estado;
        }).catch(() => {});
      })
      .catch(() => {
        if (!vigente) return;
        manifiesto = null;
        sinManifiesto = true;
        alCambiarManifiesto?.(false);
      })
      .finally(() => {
        if (vigente) cargandoManifiesto = false;
      });
    return () => { vigente = false; };
  });

  $effect(() => {
    if (solicitudPrueba > ultimaSolicitud) {
      ultimaSolicitud = solicitudPrueba;
      if (manifiesto && comandoArrancar && !corrida) {
        confirmando = 'probar';
      }
    }
  });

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

  async function ejecutarConfirmado() {
    if (!confirmando || !manifiesto || !repo || ocupado) return;
    const accion = confirmando;
    confirmando = null;
    const ruta = repo.trim();
    const base_commit = manifiesto.base_commit;

    if (accion === 'probar') {
      if (corrida) return;
      salida = [];
      arrancando = true;
      const r = await operar(() => apps<{ id: string; url?: string }>('probar', { repo: ruta, base_commit, confirmado: true }));
      arrancando = false;
      if (r && montado) {
        if (terminadasAlArrancar.has(r.id)) estado = 'El proceso terminó.';
        else {
          corrida = r.id;
          estado = 'La app está corriendo en aislamiento.';
          if (r.url) previewApp.activa = { id: r.id, url: r.url, repo: ruta };
        }
      }
      terminadasAlArrancar.clear();
      return;
    }

    if (accion === 'probar_tests') {
      const r = await operar(() =>
        apps<{ paso: boolean; codigo: number; stdout: string; stderr: string }>('probar_tests', { repo: ruta, base_commit, confirmado: true }),
      );
      if (r) {
        salida = [...salida, r.stdout, r.stderr].filter(Boolean).slice(-200);
        estado = r.paso ? 'Las pruebas terminaron correctamente.' : `Las pruebas terminaron con código ${r.codigo}.`;
      }
      return;
    }

    await operar(
      () => apps<{ mensaje: string }>('preparar', { repo: ruta, base_commit, confirmado: true }),
      x => x.mensaje,
    );
  }

  async function detener() {
    if (!corrida) return;
    await operar(() => apps('detener', { id: corrida }));
  }

  async function abrirPreview() {
    if (!previewApp.activa?.url) return;
    await operar(
      () => apps('abrir_preview', { url: previewApp.activa?.url }),
      () => 'Se abrió la app en el navegador predeterminado.',
    );
  }

  async function copiarSalida(evento: MouseEvent & { currentTarget: HTMLButtonElement }) {
    avisoCopia = '';
    if (await copiar(salida.join('\n'), evento.currentTarget)) {
      avisoCopia = 'Salida copiada.';
    }
  }

  function quitarPreview() {
    if (previewApp.activa?.id === corrida) previewApp.activa = null;
  }

  onMount(() => {
    montado = true;
    let desmontado = false;
    const escuchas: (() => void)[] = [];
    function registrar(quitar: () => void) {
      if (desmontado) quitar();
      else escuchas.push(quitar);
    }
    void listen<{ id: string; canal: string; texto: string }>('apps-salida', e => {
      if (e.payload.id === corrida || arrancando) {
        salida = [...salida, `[${e.payload.canal}] ${e.payload.texto}`].slice(-200);
      }
    }).then(registrar).catch(() => {
      if (!desmontado) error = 'No se pudieron escuchar los avisos de los procesos.';
    });
    void listen<{ id: string }>('apps-fin', e => {
      if (arrancando) terminadasAlArrancar.add(e.payload.id);
      if (e.payload.id !== corrida) return;
      quitarPreview();
      corrida = null;
      estado = 'El proceso terminó.';
    }).then(registrar).catch(() => {});
    return () => {
      montado = false;
      desmontado = true;
      quitarPreview();
      escuchas.forEach(quitar => quitar());
    };
  });
</script>

<section class="bloque-probar" aria-label="Probar la app">
  {#if cargandoManifiesto}
    <p class="nota">Leyendo configuración de prueba…</p>
  {:else if sinManifiesto || !manifiesto}
    <p class="nota">Esta app todavía no declara cómo se prueba.</p>
  {:else}
    <div class="comandos">
      {#if comandoArrancar}
        <div class="linea-cmd">
          <span class="etiqueta">Arrancar</span>
          <code class="seleccionable">{comandoArrancar}</code>
        </div>
      {/if}
      {#if comandoTests}
        <div class="linea-cmd">
          <span class="etiqueta">Pruebas</span>
          <code class="seleccionable">{comandoTests}</code>
        </div>
      {/if}
      {#if comandoPreparar}
        <div class="linea-cmd">
          <span class="etiqueta">Preparar</span>
          <code class="seleccionable">{comandoPreparar}</code>
        </div>
      {/if}
      {#if manifiesto.manifiesto.arrancar.url}
        <p class="meta">Vista previa local: <code class="seleccionable">{manifiesto.manifiesto.arrancar.url}</code></p>
      {/if}
    </div>

    {#if confirmando}
      <div class="confirmacion" role="region" aria-label="Confirmar ejecución">
        <p>{textoConfirmar(confirmando, manifiesto.manifiesto.red)}</p>
        <div class="botones-confirmar">
          <button type="button" class="control-vista" disabled={ocupado} onclick={ejecutarConfirmado}>
            {etiquetaConfirmar(confirmando)}
          </button>
          <button type="button" class="control-vista" disabled={ocupado} onclick={() => (confirmando = null)}>
            Cancelar
          </button>
        </div>
      </div>
    {:else}
      <div class="acciones-probar">
        {#if comandoArrancar && !corrida}
          <button type="button" class="control-vista" disabled={ocupado} onclick={() => (confirmando = 'probar')}>Probar</button>
        {/if}
        {#if corrida}
          <button type="button" class="control-vista" disabled={ocupado} onclick={detener}>Detener</button>
        {/if}
        {#if corrida && previewApp.activa?.id === corrida}
          <button type="button" class="control-vista" disabled={ocupado} onclick={abrirPreview}>Abrir en el navegador</button>
        {/if}
        {#if comandoTests}
          <button type="button" class="control-vista" disabled={ocupado || !!corrida} onclick={() => (confirmando = 'probar_tests')}>Ejecutar pruebas</button>
        {/if}
        {#if comandoPreparar}
          <button type="button" class="control-vista" disabled={ocupado || !!corrida} onclick={() => (confirmando = 'preparar')}>Preparar dependencias</button>
        {/if}
      </div>
    {/if}

    {#if salida.length}
      <div class="cabecera-salida">
        <h4>Salida del proceso</h4>
        <button type="button" class="control-vista" onclick={copiarSalida}>Copiar</button>
      </div>
      <pre class="salida seleccionable">{salida.join('\n')}</pre>
    {/if}
  {/if}

  <div aria-live="polite">
    {#if estado}<p class="estado" role="status">{estado}</p>{/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if avisoCopia}<span class="solo-lectores" role="status">{avisoCopia}</span>{/if}
  </div>
</section>

<style>
  .bloque-probar {
    display: grid;
    gap: 8px;
    padding-block: 10px;
    border-bottom: 1px solid var(--linea);
  }

  .nota, .meta, .estado, .error {
    margin: 0;
    font-size: 12px;
    line-height: 1.45;
  }

  .nota, .meta {
    color: var(--txt3);
  }

  .estado {
    color: var(--txt2);
  }

  .error {
    color: var(--rojo);
  }

  .comandos {
    display: grid;
    gap: 4px;
  }

  .linea-cmd {
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr);
    gap: 6px;
    align-items: baseline;
    font-size: 12px;
  }

  .etiqueta {
    color: var(--txt3);
  }

  code {
    font-family: var(--mono);
    font-size: 11px;
    color: var(--txt);
    overflow-wrap: anywhere;
  }

  .acciones-probar, .botones-confirmar {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .confirmacion {
    display: grid;
    gap: 8px;
    padding: 8px 10px;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--fondo);
  }

  .confirmacion p {
    margin: 0;
    font-size: 12px;
    line-height: 1.45;
    color: var(--txt);
    overflow-wrap: anywhere;
  }

  .cabecera-salida {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .cabecera-salida h4 {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    color: var(--txt2);
  }

  .salida {
    margin: 0;
    padding: 8px;
    max-height: 16rem;
    overflow: auto;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--fondo);
    font-family: var(--mono);
    font-size: 11px;
    line-height: 1.4;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
