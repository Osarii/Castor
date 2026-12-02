<script lang="ts">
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
  <h3>Secretos y dependencias</h3>
  <p>Revisa secretos en líneas agregadas y dependencias nuevas o modificadas, incluidas las transitivas de archivos de bloqueo. Los valores de los secretos nunca se muestran.</p>
  <div class="acciones">
    <button disabled={ocupado} onclick={() => ejecutar(() => analizar(false))}>Analizar sin red</button>
    <button disabled={ocupado} onclick={() => ejecutar(() => analizar(true))}>Analizar y consultar OSV</button>
    <button disabled={ocupado || !estado} onclick={() => ejecutar(activar)}>{estado?.activo ? 'Desactivar comprobación' : 'Activar comprobación'}</button>
    <button disabled={ocupado} onclick={() => ejecutar(consultar)}>Actualizar estado</button>
  </div>
  <p class="ayuda">Consultar OSV envía únicamente ecosistema, nombre y versión exacta de hasta 100 dependencias. Sin red, con error o sin versión exacta: revisar. No se envían código, rutas ni archivos.</p>
  {#if ocupado}<p role="status">Comprobando…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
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
  section { display:grid;gap:12px;min-width:0;padding-block:20px;border-top:1px solid var(--linea); }
  h3,p { margin:0; }
  h3 { font-size:var(--f-base); }
  p,li { line-height:1.5;overflow-wrap:anywhere;max-width:72ch; }
  .ayuda { color:var(--txt2);font-size:var(--f-sec); }
  .acciones { display:flex;flex-wrap:wrap;gap:10px; }
  button { font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);min-height:2.75rem;padding:8px 12px;max-width:100%;cursor:pointer; }
  button:hover:not(:disabled) { background:var(--hover); }
  button:disabled { opacity:.6;cursor:default; }
  :is(button,summary):focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  ul { list-style:none;padding:0;margin:0;display:grid;gap:12px; }
  li { display:grid;gap:4px; }
  summary { cursor:pointer;padding-block:10px; }
  code { font-size:var(--f-sec); }
</style>
