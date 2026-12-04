<script lang="ts">
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { onMount } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import { activarSeguridad, analizarSeguridad, estadoSeguridad } from './servicio';
  import { resumenSeguridad, type EstadoSeguridad, type InformeSeguridad } from './seguridad';
  let { repo }: { repo: string } = $props();
  let estado = $state<EstadoSeguridad | null>(null);
  let informe = $state<InformeSeguridad | null>(null);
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
    const nuevo = await estadoSeguridad(repo);
    if (montado) estado = nuevo;
  }
  async function activar() {
    const nuevo = await activarSeguridad(repo, !estado?.activo);
    if (montado) estado = nuevo;
  }
  async function analizar(red: boolean) {
    if (montado) informe = null;
    const nuevo = await analizarSeguridad(repo, red);
    if (montado) informe = nuevo;
  }
  onMount(() => { void ejecutar(consultar); return () => { montado = false; }; });
</script>

<section aria-label="Secretos y dependencias" aria-busy={ocupado}>
  <p>Revisa secretos en líneas agregadas y dependencias nuevas o modificadas, incluidas las transitivas de archivos de bloqueo. Los valores de los secretos nunca se muestran.</p>
  <BarraAcciones etiqueta="Acciones de seguridad">
    <button class="b primario" disabled={ocupado} onclick={() => ejecutar(() => analizar(false))}>Analizar sin red</button>
    <button disabled={ocupado} onclick={() => ejecutar(() => analizar(true))}>Analizar y consultar OSV</button>
    <button disabled={ocupado || !estado} onclick={() => ejecutar(activar)}>{estado?.activo ? 'Desactivar comprobación' : 'Activar comprobación'}</button>
    <button disabled={ocupado} onclick={() => ejecutar(consultar)}>Actualizar estado</button>
  </BarraAcciones>
  <p class="ayuda">Consultar OSV envía únicamente ecosistema, nombre y versión exacta de hasta 100 dependencias. Sin red, con error o sin versión exacta: revisar. No se envían código, rutas ni archivos.</p>
  {#if ocupado}<p role="status">Comprobando…</p>{/if}
  {#if error}<EstadoVacio tipo="error" titulo="No se pudo completar la comprobación" detalle={error} />{/if}
  {#if estado}<p class="ayuda" role="status">{estado.activo ? 'Activa para las tareas y antes de integrar. Rompe y revisar detienen el avance automático. El motor usa respuestas OSV de menos de 24 horas; si faltan, solicita revisión.' : 'Desactivada. Analizar manualmente no la activa ni cambia las tareas.'}</p>{/if}
  {#if informe}
    <p role="status">{resumenSeguridad(informe)}</p>
    <p class="ayuda">Base <code>{informe.base.slice(0,12)}</code>. Compara HEAD con los cambios locales, incluidos archivos nuevos. Vuelve a analizar después de editar.</p>
    <ul aria-label="Hallazgos de seguridad">
      {#each informe.hallazgos as h}
        <li><strong>{h.nivel === 'rompe' ? 'Rompe' : h.nivel === 'revisar' ? 'Revisar' : 'Comprobado'}</strong> {h.mensaje}
          {#if h.archivo}<span><code>{h.archivo}</code>{h.linea ? ` · línea ${h.linea}` : ''}</span>{/if}
        </li>
      {/each}
    </ul>
    {#if informe.paquetes.length}
      <details use:plegable><summary>Dependencias nuevas o modificadas ({informe.paquetes.length})</summary>
        <ul>{#each informe.paquetes as p}<li><code>{p.nombre}</code> · {p.version === 'sin-version-exacta' ? 'Sin versión exacta' : p.version} · {p.ecosistema}</li>{/each}</ul>
      </details>
    {/if}
  {:else}<p class="ayuda">Abrir el panel solo consulta la activación. No analiza archivos ni usa la red.</p>{/if}
  <p class="ayuda">Detección aproximada: claves registradas y patrones conocidos; similitud de una letra con una lista local de paquetes populares. Lee bun.lock de texto (v1/v2), Cargo.lock canónico (v3/v4) y package-lock.json o npm-shrinkwrap.json (v2/v3). Otros bloqueos, rangos, TOML complejo, binarios, enlaces o límites excedidos requieren revisión. No garantiza detectar todos los secretos ni nombres falsos. Hasta 256 archivos, 256 KiB por archivo y 4 MiB de cambios.</p>
</section>

<style>
  ul { display:grid;gap:.75rem; }
</style>
