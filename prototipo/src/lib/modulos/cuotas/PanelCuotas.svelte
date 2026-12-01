<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import CuotaCuenta from './CuotaCuenta.svelte';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import { nombres, type CuentaCuota } from './modelo';
  import { servicioCuotas } from './servicio';
  let cuentas = $state<CuentaCuota[]>([]);
  let error = $state('');
  let cargando = $state(false);
  async function listar() {
    cargando = true;
    error = '';
    try { cuentas = await servicioCuotas.listar(); }
    catch { error = 'No se pudieron leer las cuentas locales. Esta vista requiere Quimera de escritorio.'; }
    finally { cargando = false; }
  }
  onMount(() => { void listar(); });
</script>

<section class="panel-cuotas" aria-label="Cuotas por cuenta">
  <header><h2>Cuotas por cuenta</h2><button class="b" disabled={cargando} onclick={listar}>Actualizar cuentas</button></header>
  <details use:plegable>
    <summary>Cómo se leen las cuotas</summary>
    <p>Porcentajes usados, sin sumar perfiles: pueden compartir suscripción. La píldora muestra la Sesión de la última cuenta consultada por proveedor.</p>
    <p>Codex se consulta a pedido; mínimo cinco minutos entre consultas por perfil. Puede contactar a OpenAI. Abrir este panel no consulta Codex.</p>
    <p>«Recibido» es la hora local de recepción, no la de medición. La lectura se conserva durante esta sesión de Quimera; no se estima con el consumo histórico. Fuente de Codex: app-server del perfil indicado.</p>
  </details>
  {#if cargando}<p role="status">Leyendo cuentas…</p>{/if}
  {#if error}<p transition:suave|global role="alert">{error}</p>{/if}
  {#each cuentas as cuenta (`${cuenta.proveedor}:${cuenta.id}`)}
    <article>
      <h3><IconoIa proveedor={cuenta.proveedor === 'agy' ? 'antigravity-gemini' : cuenta.proveedor} tamano={18} /><span>{nombres[cuenta.proveedor]} · {cuenta.nombre}<small>{cuenta.id}</small></span></h3>
      <CuotaCuenta proveedor={cuenta.proveedor} cuenta={cuenta.id} />
    </article>
  {/each}
  {#if !cargando && !error && !cuentas.length}<p>No hay cuentas disponibles.</p>{/if}
</section>

<style>
  section { display:grid; gap:10px; min-width:0; padding:12px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--cuotas-fondo,var(--panel)); backdrop-filter:none; -webkit-backdrop-filter:none; }
  header { display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; }
  h2,h3,p { margin:0; } h2 { font-size:1rem; }
  h3 { display:flex; align-items:center; gap:8px; font-size:var(--f-sec); margin-bottom:8px; overflow-wrap:anywhere; }
  h3 span { min-width:0; } small { display:block; color:var(--txt2); font-weight:400; }
  p { color:var(--txt2); line-height:1.5; margin-top:8px; }
  details { font-size:var(--f-sec); color:var(--txt2); } summary { cursor:pointer; }
  article { min-width:0; padding:10px; background:var(--cuotas-tarjeta,var(--panel)); border:1px solid var(--linea2); border-radius:var(--r-control); }
</style>
