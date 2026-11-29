<script lang="ts">
  import { onMount } from 'svelte';
  import CuotaCuenta from './CuotaCuenta.svelte';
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

<section aria-label="Cuotas por cuenta">
  <header><h2>Cuotas por cuenta</h2><p>Solo lecturas atribuibles al perfil consultado. Los perfiles pueden representar la misma suscripción; sus cuotas no se suman.</p></header>
  <button class="b" disabled={cargando} onclick={listar}>Actualizar lista de cuentas</button>
  {#if cargando}<p role="status">Leyendo cuentas…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#each cuentas as cuenta (`${cuenta.proveedor}:${cuenta.id}`)}
    <article><h3>{nombres[cuenta.proveedor]} · {cuenta.nombre}</h3><CuotaCuenta proveedor={cuenta.proveedor} cuenta={cuenta.id} /></article>
  {/each}
</section>

<style>
  section { display:grid; gap:16px; min-width:0; }
  h2,h3,p { margin:0; } h2 { font-size:1.25rem; } h3 { font-size:1rem; margin-bottom:12px; }
  p { color:var(--txt2); line-height:1.5; margin-top:8px; }
  article { padding:16px; background:var(--panel); border:1px solid var(--linea); border-radius:var(--r-control); }
  button { justify-self:start; }
</style>
