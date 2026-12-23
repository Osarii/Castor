<script lang="ts">
  import { onMount } from 'svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { integraciones, mensajeSeguro } from '../comun/servicio';
  import type { ListaTrello, TableroTrello, TarjetaTrello } from '../comun/tipos';
  import { notificar } from '$lib/ui/notificaciones/estado.svelte';
  let { conectado = false, onCambio = () => {} }: { conectado?: boolean; onCambio?: () => void } = $props();
  let apiKey = $state(''), token = $state(''), tableros = $state<TableroTrello[]>([]), listas = $state<ListaTrello[]>([]), tarjetas = $state<TarjetaTrello[]>([]);
  let tablero = $state(''), listaNueva = $state(''), titulo = $state(''), descripcion = $state('');
  let edicion = $state(''), tituloEdicion = $state(''), descripcionEdicion = $state('');
  let cargando = $state(false), error = $state('');

  onMount(() => { if (conectado) void cargarTableros(); });
  async function cargarTableros() {
    cargando = true; error = '';
    try { tableros = await integraciones.tableros() as TableroTrello[]; if (tablero && !tableros.some(b => b.id === tablero)) tablero = ''; }
    catch (e) { error = mensajeSeguro(e, 'Trello'); }
    finally { cargando = false; }
  }
  async function cargarListas(id: string) {
    tablero = id; listas = []; tarjetas = []; error = '';
    if (!id) return;
    cargando = true;
    try {
      listas = await integraciones.listas(id) as ListaTrello[];
      const resultados = await Promise.all(listas.map(async l => (await integraciones.tarjetas(l.id) as TarjetaTrello[]).map(t => ({ ...t, idList: l.id }))));
      tarjetas = resultados.flat(); listaNueva = listas[0]?.id ?? '';
    } catch (e) { error = mensajeSeguro(e, 'Trello'); }
    finally { cargando = false; }
  }
  async function conectar() {
    cargando = true; error = '';
    try { await integraciones.trelloConectar(apiKey.trim(), token.trim()); apiKey = ''; token = ''; notificar('exito', 'Trello quedó conectado.'); onCambio(); await cargarTableros(); }
    catch (e) { error = mensajeSeguro(e, 'Trello'); }
    finally { cargando = false; }
  }
  async function crearTarjeta() {
    if (!listaNueva || !titulo.trim()) return;
    if (!confirm(`¿Crear la tarjeta «${titulo.trim()}» en Trello?`)) return;
    cargando = true; error = '';
    try { await integraciones.crearTarjeta(listaNueva, titulo.trim(), descripcion, true); titulo = ''; descripcion = ''; notificar('exito', 'Tarjeta creada en Trello.'); await cargarListas(tablero); }
    catch (e) { error = mensajeSeguro(e, 'Trello'); }
    finally { cargando = false; }
  }
  function editar(t: TarjetaTrello) { edicion = t.id; tituloEdicion = t.name; descripcionEdicion = t.desc ?? ''; }
  async function guardarEdicion(id: string) {
    if (!confirm(`¿Guardar los cambios de «${tituloEdicion.trim()}» en Trello?`)) return;
    cargando = true; error = '';
    try { await integraciones.editarTarjeta(id, tituloEdicion.trim(), descripcionEdicion, true); edicion = ''; notificar('exito', 'Tarjeta actualizada.'); await cargarListas(tablero); }
    catch (e) { error = mensajeSeguro(e, 'Trello'); }
    finally { cargando = false; }
  }
  async function mover(t: TarjetaTrello, destino: string) {
    if (!destino || destino === t.idList) return;
    const nombre = listas.find(l => l.id === destino)?.name ?? 'otra lista';
    if (!confirm(`¿Mover «${t.name}» a «${nombre}»?`)) return;
    cargando = true; error = '';
    try { await integraciones.moverTarjeta(t.id, destino, true); notificar('exito', 'Tarjeta movida.'); await cargarListas(tablero); }
    catch (e) { error = mensajeSeguro(e, 'Trello'); }
    finally { cargando = false; }
  }
</script>

<section class="proveedor" aria-label="Integración con Trello">
  {#if !conectado}
    <p>Conectá Trello con una clave API y un token personal. Las credenciales se validan y se guardan en el llavero del sistema.</p>
    <label>Clave API de Trello<input autocomplete="off" spellcheck="false" bind:value={apiKey} /></label>
    <label>Token personal<input type="password" autocomplete="new-password" bind:value={token} /></label>
    <BotonPagina tamano="fila" ocupado={cargando} disabled={!apiKey.trim() || !token.trim()} onclick={conectar}>Conectar Trello</BotonPagina>
  {:else}
    <div class="cabecera"><BotonPagina tamano="fila" variante="suave" onclick={cargarTableros} disabled={cargando}>Actualizar</BotonPagina></div>
    <label>Tablero<select value={tablero} onchange={e => void cargarListas(e.currentTarget.value)}><option value="">Elegí un tablero</option>{#each tableros as b (b.id)}<option value={b.id}>{b.name}</option>{/each}</select></label>
    {#if tablero}
      <form onsubmit={e => { e.preventDefault(); void crearTarjeta(); }}>
        <label>Lista para la nueva tarjeta<select bind:value={listaNueva}><option value="">Elegí una lista</option>{#each listas as l (l.id)}<option value={l.id}>{l.name}</option>{/each}</select></label>
        <label>Nombre<input bind:value={titulo} maxlength="200" /></label><label>Descripción<textarea bind:value={descripcion} maxlength="10000" rows="2"></textarea></label>
        <BotonPagina tamano="fila" type="submit"  ocupado={cargando} disabled={!listaNueva || !titulo.trim()}>Crear tarjeta</BotonPagina>
      </form>
      {#if cargando}<p role="status">Cargando listas y tarjetas…</p>{:else if !listas.length}<p role="status">Este tablero no tiene listas abiertas.</p>{:else if !tarjetas.length}<p role="status">No hay tarjetas abiertas en este tablero.</p>{/if}
      {#each listas as l (l.id)}
        <section class="lista" aria-label={l.name}><h3>{l.name}</h3>
          {#each tarjetas.filter(t => t.idList === l.id) as t (t.id)}
            <article><strong>{t.name}</strong>
              {#if edicion === t.id}
                <label>Nombre<input bind:value={tituloEdicion} maxlength="200" /></label><label>Descripción<textarea bind:value={descripcionEdicion} rows="2"></textarea></label>
                <BotonPagina tamano="fila" variante="suave" onclick={() => void guardarEdicion(t.id)} ocupado={cargando}>Guardar</BotonPagina><BotonPagina tamano="fila" variante="discreto" onclick={() => edicion = ''}>Cancelar</BotonPagina>
              {:else}
                {#if t.desc}<p>{t.desc}</p>{/if}<div class="acciones"><BotonPagina tamano="fila" variante="suave" onclick={() => editar(t)}>Editar</BotonPagina>
                  <select aria-label={`Mover ${t.name} a otra lista`} value={t.idList} onchange={e => void mover(t, e.currentTarget.value)}>{#each listas as destino (destino.id)}<option value={destino.id}>{destino.name}</option>{/each}</select>
                </div>
              {/if}
            </article>
          {/each}
        </section>
      {/each}
    {/if}
  {/if}
  {#if error}<p role="alert">{error} {conectado ? 'Revisá la conexión y volvé a intentar.' : 'Revisá la clave y el token antes de volver a intentar.'}</p>{/if}
</section>

<style>
  .proveedor, form, label, .lista, article { display:grid; gap:8px; min-width:0; }
  .proveedor { gap:14px; justify-items:start; }
  form, .proveedor > label, .lista { width:100%; }
  form, article { justify-items:start; }
  article > label { width:100%; }
  h3 { margin:0; font:700 21px/1.15 var(--titulo); }
  p, label { margin:0; color:var(--txt2); }
  input, select, textarea { box-sizing:border-box; min-width:0; max-width:100%; padding:8px 10px; border:0; border-radius:8px; background:var(--hoy-suave); color:var(--txt); font:inherit; }
  :is(input, select, textarea):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  textarea { resize:vertical; }
  article { padding-block-start:4px; }
  .acciones { display:flex; flex-wrap:wrap; gap:6px; }
  [role='alert'] { color:var(--hoy-rojo-texto); }
</style>
