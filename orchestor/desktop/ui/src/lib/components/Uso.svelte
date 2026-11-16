<script>
  import { onMount } from 'svelte';
  import { llamarComando } from '../api.js';
  let filas = $state([]);
  let error = $state('');
  onMount(() => { llamarComando('uso').then(data => filas = data).catch(e => error = e.message); });
  const dato = value => value == null ? 'sin dato' : value;
</script>

<section style="padding: 2rem; overflow: auto">
  <h1>Uso y cuotas</h1>
  <p>Datos de las invocaciones registradas por Weir.</p>
  {#if error}<p role="alert">{error}</p>{:else if filas.length === 0}<p>Sin datos de uso registrados.</p>{:else}
    <table><thead><tr><th>Periodo</th><th>Misión</th><th>Proveedor</th><th>Rol</th><th>Entrada</th><th>Salida</th><th>Costo USD</th><th>Límite</th><th>Reinicio</th></tr></thead>
      <tbody>{#each filas as fila}<tr><td>{fila.periodo}</td><td>{fila.mision}</td><td>{fila.proveedor}</td><td>{fila.rol}</td><td>{dato(fila.entrada)}</td><td>{dato(fila.salida)}</td><td>{dato(fila.costo_usd)}</td><td>{dato(fila.limite)}</td><td>{dato(fila.reinicio)}</td></tr>{/each}</tbody>
    </table>
  {/if}
</section>

<style>
  h1 { font-size: 1.4rem; margin: 0 0 .5rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { padding: .65rem; border-bottom: 1px solid currentColor; text-align: left; white-space: nowrap; }
</style>
