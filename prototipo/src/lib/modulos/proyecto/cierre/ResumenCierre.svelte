<script lang="ts">
  import { accionCierre, leerCierre, prepararWebCierre } from './servicio';
  import { abrirEnNavegadorIntegrado, seccionesResumen, textoCierre, type CierreProyecto } from './recorridoModelo';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import { relleno } from '$lib/ui/movimiento';

  const { irDiseno } = usarNavegacion();
  let { id, proyectoId, abrirRecorrido, alAbrirRecorrido }: {
    id: string; proyectoId: string; abrirRecorrido: boolean; alAbrirRecorrido: () => void;
  } = $props();
  const titulo = $props.id();
  let cierre = $state<CierreProyecto | null>(null);
  let errorLectura = $state('');
  let aviso = $state('');
  let ocupado = $state(false);
  let visor = $state(false);
  let revision = $state(0);
  const terminado = $derived(cierre?.estado === 'terminado');
  const secciones = $derived(seccionesResumen(cierre?.resumen ?? ''));

  $effect(() => {
    const objetivo = id;
    void revision;
    let vigente = true;
    let temporizador: ReturnType<typeof setTimeout> | undefined;
    const leer = async () => {
      let seguir = true;
      try {
        const estado = await leerCierre(objetivo);
        if (!vigente) return;
        cierre = estado;
        errorLectura = '';
        seguir = estado?.estado !== 'terminado' && estado?.estado !== 'fallido';
      } catch (error) { if (vigente) errorLectura = String(error); }
      if (vigente && seguir) temporizador = setTimeout(leer, 2000);
    };
    if (enEscritorio) void leer();
    return () => { vigente = false; clearTimeout(temporizador); };
  });

  $effect(() => {
    if (abrirRecorrido && terminado) { visor = true; alAbrirRecorrido(); }
  });

  async function actuar(accion: 'copiar' | 'guardar' | 'rehacer' | 'abrir_web', paso?: number) {
    ocupado = true;
    aviso = '';
    try {
      if (accion === 'copiar') {
        await (await import('@tauri-apps/plugin-clipboard-manager')).writeText(cierre?.resumen ?? '');
        aviso = 'Resumen copiado.';
      } else {
        await accionCierre(id, accion, paso);
        if (accion === 'rehacer') { cierre = null; revision++; }
        if (accion === 'abrir_web') aviso = 'La vista previa se abrió en el navegador del sistema y estará disponible durante 15 minutos.';
      }
    } catch (error) { aviso = String(error); }
    finally { ocupado = false; }
  }

  async function abrirIntegrado(paso?: number) {
    ocupado = true;
    aviso = '';
    try {
      await abrirEnNavegadorIntegrado(id, proyectoId, {
        paso,
        preparar: prepararWebCierre,
        abrirDiseno: irDiseno,
        cerrarVisor: () => { visor = false; aviso = ''; },
      });
    } catch (error) { aviso = String(error); }
    finally { ocupado = false; }
  }
</script>

{#if enEscritorio}
  <section class="cierre" aria-labelledby={titulo}>
    <header class="barra-vista-app">
      <h2 class="titulo-vista-app" id={titulo}>{terminado ? 'Proyecto terminado' : 'Verificación final'}</h2>
      <span class="relleno-vista"></span>
      {#if terminado}
        <button class="control-vista primaria-vista" use:relleno onclick={() => visor = true}>Ver recorrido</button>
      {:else if cierre?.estado === 'fallido'}
        <button class="control-vista primaria-vista" use:relleno disabled={ocupado} onclick={() => actuar('rehacer')}>Volver a verificar</button>
      {/if}
    </header>
    {#if terminado}
      <div class="acciones">
        {#if cierre?.web && !cierre.humo_superado}
          <button class="control-vista" disabled={ocupado} onclick={() => actuar('rehacer')}>Verificar aplicación completa</button>
        {/if}
        <button class="control-vista" disabled={ocupado} onclick={() => actuar('copiar')}>Copiar resumen</button>
        <button class="control-vista" disabled={ocupado} onclick={() => actuar('guardar')}>Guardar como…</button>
      </div>
      <div class="resumen">
        {#each secciones as seccion}
          <h3>{seccion.titulo}</h3>
          <p>{seccion.cuerpo}</p>
        {/each}
      </div>
    {:else}
      <p class="mensaje" role="status">{errorLectura || textoCierre(cierre)}</p>
      {#if cierre?.error}<p class="mensaje">{cierre.error}</p>{/if}
    {/if}
    {#if aviso && !visor}<p class="mensaje" role="status">{aviso}</p>{/if}
  </section>

  {#if visor && cierre}
    {#await import('./VisorRecorrido.svelte') then modulo}
      <modulo.default {id} pasos={cierre.pasos} {ocupado} {aviso}
        abrirWeb={cierre.web ? () => void abrirIntegrado() : undefined}
        abrirPaso={cierre.web ? paso => void abrirIntegrado(paso) : undefined}
        abrirSistema={cierre.web ? paso => void actuar('abrir_web', paso) : undefined}
        cerrar={() => { visor = false; aviso = ''; }} />
    {/await}
  {/if}
{/if}

<style>
  .cierre { border-bottom:1px solid var(--linea); background:var(--panel); }
  .acciones { display:flex; flex-wrap:wrap; gap:6px; padding:8px 14px; border-bottom:1px solid var(--linea); }
  .resumen { display:grid; grid-template-columns:minmax(105px, 148px) minmax(0, 1fr); gap:0 18px; padding:0 14px; font-size:13px; }
  .resumen h3, .resumen p { margin:0; padding:10px 0; border-bottom:1px solid var(--linea); }
  .resumen h3 { font-size:13px; }
  .resumen p, .mensaje { white-space:pre-wrap; overflow-wrap:anywhere; user-select:text; }
  .mensaje { margin:0; padding:10px 14px; font-size:13px; }
  @media (max-width:520px) { .resumen { display:block; } .resumen h3 { border:0; padding-bottom:0; } }
</style>
