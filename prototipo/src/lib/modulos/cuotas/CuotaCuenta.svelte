<script lang="ts">
  import { onMount } from 'svelte';
  import { ventanas, type Lectura, type Proveedor } from './modelo';
  import { servicioCuotas } from './servicio';

  let { proveedor, cuenta, servicio = servicioCuotas }: {
    proveedor: Proveedor; cuenta: string; servicio?: typeof servicioCuotas;
  } = $props();
  let lectura = $state<Lectura | null>(null);
  let cargando = $state(false);
  let error = $state('');
  async function consultar() {
    if (cargando) return;
    cargando = true;
    error = '';
    try { lectura = await servicio.consultar(proveedor, cuenta); }
    catch { error = 'No se pudo verificar la cuota de esta cuenta. Vuelve a consultar.'; }
    finally { cargando = false; }
  }
  onMount(() => { if (proveedor !== 'codex') void consultar(); });
</script>

<section aria-label="Cuota restante">
  {#if proveedor === 'codex' || error}
    <button class="b" type="button" disabled={cargando} onclick={consultar}>{cargando ? 'Consultando cuota…' : 'Consultar cuota'}</button>
  {/if}
  {#if proveedor === 'codex'}<p>Consulta a pedido; mínimo cinco minutos entre consultas por perfil. Codex puede contactar a OpenAI.</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  <div aria-live="polite" aria-busy={cargando}>
    {#each ventanas(lectura) as ventana}
      <p><strong>{ventana.nombre}: {ventana.restante == null ? 'Sin dato' : `${ventana.restante.toLocaleString('es')}% restante`}</strong></p>
      {#if ventana.restante == null}<p>{lectura ? ventana.motivo : 'Todavía no se consultó esta cuenta.'}</p>{/if}
      <p>Reinicia: {ventana.reinicio}{ventana.reinicio === 'Sin dato' ? ' · El proveedor no informó una fecha verificable.' : ''}</p>
      {#if ventana.reinicioPasado}<p>El reinicio ya pasó; la lectura no confirma la cuota actual.</p>{/if}
    {/each}
    <p>Dato recibido: {lectura?.recibidoEn ? new Date(lectura.recibidoEn).toLocaleString('es') : 'Sin dato'}. {lectura?.recibidoEn ? 'Hora local de recepción; el proveedor no informa la hora de medición.' : 'No hay una lectura de cuota verificable.'}</p>
    {#if error && lectura?.datos}<p>Se conserva la lectura anterior.</p>{/if}
    {#if lectura?.datos}<p>Fuente: Codex app-server, perfil {cuenta}. No se deriva del consumo histórico.</p>{/if}
  </div>
</section>

<style>
  section { display:grid; gap:8px; min-width:0; font-size:var(--f-sec); }
  p { margin:4px 0; color:var(--txt2); line-height:1.5; overflow-wrap:anywhere; }
  strong { color:var(--txt); }
  button { justify-self:start; }
</style>
