<script lang="ts">
  import { relleno } from '$lib/ui/movimiento';
  import { motor } from './motor/estado';
  import DetalleArchivo from './DetalleArchivo.svelte';
  import { textoRuta, type Solicitud } from './motor/modelo';
  let { solicitudes }: { solicitudes: Solicitud[] } = $props();
  let ocupado = $state('');
  let error = $state('');
  async function decidir(s: Solicitud, aprobar: boolean) {
    ocupado = s.id;
    error = '';
    try {
      if (aprobar) await motor.aprobar(s.id, s.huella);
      else await motor.rechazar(s.id);
    } catch (e) { error = String(e); }
    finally { await motor.cargarCorridas(s.automatizacion_id).catch(() => {}); ocupado = ''; }
  }
</script>
{#if solicitudes.length}
  <section class="esperas" aria-label="Espera tu aprobación">
    <h2>Espera tu aprobación</h2>
    {#each solicitudes as s (s.id)}
      <article>
        <p class="auto-meta">{$motor.lista.find(a => a.id === s.automatizacion_id)?.nombre ?? 'Automatización'} · {textoRuta(s.ruta)}</p>
        <DetalleArchivo accion={s.accion} />
        <div class="auto-controles">
          <button class="control-vista primaria-vista" disabled={!!ocupado} use:relleno onclick={e => { if (e.isTrusted) void decidir(s, true); }}>Aprobar</button>
          <button class="control-vista" disabled={!!ocupado} onclick={e => { if (e.isTrusted) void decidir(s, false); }}>Rechazar</button>
        </div>
      </article>
    {/each}
    {#if error}<p class="auto-error" role="alert">{error}</p>{/if}
  </section>
{/if}
<style>
  .esperas { padding: 14px; display:grid; gap:18px; }
  h2 { margin:0; font-size:24px; color:var(--hoy-rojo-texto); }
  p { margin:0; overflow-wrap:anywhere; }
  article { display:grid; gap:8px; min-width:0; }
</style>
