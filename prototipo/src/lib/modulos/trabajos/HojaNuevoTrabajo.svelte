<script lang="ts">
  import { cerrarHojaNuevo, crearNuevoTrabajo, dispositivos, trabajos } from '$lib/estado';
  import type { SectorTrabajo } from '$lib/tipos';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import SelectorAjuste from '$lib/modulos/ajustes/SelectorAjuste.svelte';

  const RESPONSABLES = ['Ana Mora (yo)', 'Quimera con mi revisión', 'Por asignar'];
  const SECTORES: readonly SectorTrabajo[] = ['Comercio', 'Salud', 'Logística', 'Servicios'];

  let cliente = $state('');
  let nombre = $state('');
  let sector = $state<SectorTrabajo>('Comercio');
  let responsable = $state(RESPONSABLES[0]);
  let guardando = $state(false);
  let errorLocal = $state<string | null>(null);
  const enfocar = (nodo: HTMLInputElement) => { nodo.focus(); };

  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!dispositivos.escritorioConectado) { errorLocal = 'Sin conexión con el escritorio. Reconectá para crear trabajos.'; return; }
    if (!cliente.trim()) { errorLocal = 'Escribí el nombre del cliente.'; return; }
    guardando = true;
    errorLocal = null;
    const res = await crearNuevoTrabajo({ cliente: cliente.trim(), titulo: nombre.trim() || undefined, sector, responsable });
    guardando = false;
    if (res) { cliente = ''; nombre = ''; responsable = RESPONSABLES[0]; }
    else errorLocal = trabajos.error ?? 'No se pudo crear el trabajo.';
  }
</script>

{#if trabajos.hojaNuevoAbierta}
  <form aria-label="Nuevo trabajo" onsubmit={enviar}>
    <LineaAjuste titulo="Cliente">
      {#snippet control(id)}<input {id} class="aj-campo" use:enfocar required placeholder="Ej. Panadería El Trigo" bind:value={cliente} onkeydown={e => { if (e.key === 'Escape' && !guardando) { e.stopPropagation(); cerrarHojaNuevo(); } }} />{/snippet}
    </LineaAjuste>
    <LineaAjuste titulo="Nombre del trabajo" detalle="Podés dejarlo vacío.">
      {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} class="aj-campo" placeholder="Ej. Pedidos diarios conectados" bind:value={nombre} />{/snippet}
    </LineaAjuste>
    <LineaAjuste titulo="Sector">{#snippet control()}<SelectorAjuste etiqueta="Sector del trabajo" valor={sector} opciones={SECTORES.map(s => [s, s] as const)} elegir={s => sector = s} />{/snippet}</LineaAjuste>
    <LineaAjuste titulo="Quién lo atiende">
      {#snippet control(id)}<select {id} class="aj-campo" bind:value={responsable}>{#each RESPONSABLES as r (r)}<option value={r}>{r}</option>{/each}</select>{/snippet}
      {#if errorLocal}<p class="aj-aviso mal" role="alert">{errorLocal}</p>{/if}
      <div class="pie"><button type="submit" class="aj-b lleno" disabled={guardando || !dispositivos.escritorioConectado}>{guardando ? 'Creando…' : 'Crear trabajo'}</button></div>
    </LineaAjuste>
  </form>
{/if}

<style>
  input { width:300px; max-width:100%; }
  .pie { display:flex; justify-content:flex-end; padding:10px 0 6px; }
</style>
