<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { aprobarSecreto, borrarSecreto, guardarSecreto, listarSecretos, nombrePermitido, revocarSecreto, valorPermitido, type Destino, type ListaSecretos, type Permiso } from '$lib/servicios/secretos';

  let { objetivo, tareas, enDialogo = false }: { objetivo: string; tareas: { id: string; criterio: string }[]; enDialogo?: boolean } = $props();
  let lista = $state<ListaSecretos>({ nombres: [], permisos: [] });
  let nombre = $state('');
  let valor = $state('');
  let elegido = $state('');
  let tarea = $state('');
  let destino = $state<Destino>('pruebas');
  let error = $state('');
  let abierto = $state(false);

  async function actualizar() { lista = await listarSecretos(); }
  const permisos = $derived(lista.permisos.filter((p) => p.objetivo === objetivo));
  // Un permiso se consume al despachar: la lista se refresca solo mientras la tarjeta está abierta.
  sondearVisible(
    () => actualizar().catch(() => { error = 'No se pudo consultar la bóveda'; }),
    5000,
    () => enDialogo || abierto,
    true,
  );
  async function guardar(e: SubmitEvent) {
    e.preventDefault();
    const copia = valor;
    valor = '';
    error = '';
    if (!nombrePermitido(nombre) || !valorPermitido(copia)) { error = 'Nombre o valor inválido'; return; }
    try { await guardarSecreto(nombre, copia); nombre = ''; await actualizar(); }
    catch (e) { error = String(e); }
  }
  async function permitir() {
    if (!elegido || !tarea) { error = 'Elija una clave y una fase'; return; }
    const lector = destino === 'pruebas' ? 'el comando de pruebas aislado, sin red' : 'el agente implementador y su proveedor, con acceso a red';
    if (!window.confirm(`¿Permitir que ${lector} lea ${elegido} en el próximo intento de esta fase? El permiso se consume una sola vez.`)) return;
    error = '';
    try { await aprobarSecreto({ nombre: elegido, objetivo, tarea, destino }); await actualizar(); }
    catch (e) { error = String(e); }
  }
  async function borrar(nombre: string) { try { await borrarSecreto(nombre); await actualizar(); } catch (e) { error = String(e); } }
  async function revocar(p: Permiso) { try { await revocarSecreto(p); await actualizar(); } catch (e) { error = String(e); } }
</script>

{#snippet contenido()}
  <p>Escribe claves solo aquí, nunca en el chat ni en las notas. El código de pruebas o el agente que la reciba puede leerla. Solo en memoria: se pierden al cerrar Quimera. Máximo 20 claves; cada valor admite 8–4096 bytes. El permiso vale para el próximo intento de la fase exacta y no inicia una ejecución.</p>
  <form onsubmit={guardar}>
    <label>Nombre de variable <input bind:value={nombre} autocomplete="off" placeholder="MI_CLAVE" /></label>
    <label>Valor <input type="password" bind:value={valor} autocomplete="off" /></label>
    <button type="submit" class="btn btn-pri">Guardar clave</button>
  </form>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if lista.nombres.length}
    <ul>{#each lista.nombres as n}<li>{n} <button type="button" class="btn" onclick={() => borrar(n)}>Borrar</button></li>{/each}</ul>
    <div>
      <label>Clave <select bind:value={elegido}><option value="">Elija una clave</option>{#each lista.nombres as n}<option value={n}>{n}</option>{/each}</select></label>
      <label>Fase <select bind:value={tarea}><option value="">Elija una fase</option>{#each tareas as t}<option value={t.id}>{t.criterio || t.id}</option>{/each}</select></label>
      <label>Destino <select bind:value={destino}><option value="pruebas">Solo pruebas, sin red</option><option value="implementador">Implementador y proveedor, con red</option></select></label>
      <button type="button" class="btn" onclick={permitir}>Permitir en el próximo intento</button>
    </div>
  {/if}
  {#if permisos.length}
    <p>Permisos pendientes</p>
    <ul>{#each permisos as p}<li>{p.nombre} · {p.tarea} · {p.destino} <button type="button" class="btn" onclick={() => revocar(p)}>Revocar</button></li>{/each}</ul>
  {/if}
{/snippet}

{#if enDialogo}
  <div class="claves">{@render contenido()}</div>
{:else}
  <details use:plegable class="tarjeta-secretos" bind:open={abierto}>
    <summary>Claves privadas para una fase</summary>
    {@render contenido()}
  </details>
{/if}

<style>
  .tarjeta-secretos { border: 1px solid var(--linea); border-radius: 8px; padding: 1rem; margin: 1rem 0; }
  summary { cursor: pointer; font-weight: 600; }
  form, .tarjeta-secretos div, .claves div { display: flex; flex-wrap: wrap; gap: .75rem; align-items: end; }
  label { display: grid; gap: .25rem; }
  input, select { max-width: 18rem; padding: 6px 8px; border: 1px solid var(--linea2); border-radius: var(--r-control); background: var(--campo); color: var(--txt); font: inherit; }
</style>
