<script lang="ts">
  import { onMount } from 'svelte';
  import BotonNuevo from '$lib/ui/botones/BotonNuevo.svelte';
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
    <p>Conecta Trello con una clave API y un token personal. Las credenciales se validan y se guardan en el llavero del sistema.</p>
    <label>Clave API de Trello<input autocomplete="off" spellcheck="false" bind:value={apiKey} /></label>
    <label>Token personal<input type="password" autocomplete="new-password" bind:value={token} /></label>
    <BotonNuevo variante="primario" cargando={cargando} disabled={!apiKey.trim() || !token.trim()} onclick={conectar}>Conectar Trello</BotonNuevo>
  {:else}
    <div class="cabecera"><strong>Trello conectado</strong><BotonNuevo onclick={cargarTableros} disabled={cargando}>Actualizar</BotonNuevo></div>
    <label>Tablero<select value={tablero} onchange={e => void cargarListas(e.currentTarget.value)}><option value="">Elige un tablero</option>{#each tableros as b (b.id)}<option value={b.id}>{b.name}</option>{/each}</select></label>
    {#if tablero}
      <form onsubmit={e => { e.preventDefault(); void crearTarjeta(); }}>
        <label>Lista para la nueva tarjeta<select bind:value={listaNueva}><option value="">Elige una lista</option>{#each listas as l (l.id)}<option value={l.id}>{l.name}</option>{/each}</select></label>
        <label>Nombre<input bind:value={titulo} maxlength="200" /></label><label>Descripción<textarea bind:value={descripcion} maxlength="10000" rows="2"></textarea></label>
        <BotonNuevo type="submit" variante="primario" cargando={cargando} disabled={!listaNueva || !titulo.trim()}>Crear tarjeta</BotonNuevo>
      </form>
      {#if cargando}<p role="status">Cargando listas y tarjetas…</p>{:else if !listas.length}<p role="status">Este tablero no tiene listas abiertas.</p>{:else if !tarjetas.length}<p role="status">No hay tarjetas abiertas en este tablero.</p>{/if}
      {#each listas as l (l.id)}
        <section class="lista" aria-label={l.name}><h3>{l.name}</h3>
          {#each tarjetas.filter(t => t.idList === l.id) as t (t.id)}
            <article><strong>{t.name}</strong>
              {#if edicion === t.id}
                <label>Nombre<input bind:value={tituloEdicion} maxlength="200" /></label><label>Descripción<textarea bind:value={descripcionEdicion} rows="2"></textarea></label>
                <BotonNuevo onclick={() => void guardarEdicion(t.id)} cargando={cargando}>Guardar</BotonNuevo><BotonNuevo variante="fantasma" onclick={() => edicion = ''}>Cancelar</BotonNuevo>
              {:else}
                {#if t.desc}<p>{t.desc}</p>{/if}<div class="acciones"><BotonNuevo onclick={() => editar(t)}>Editar</BotonNuevo>
                  <select aria-label={`Mover ${t.name} a otra lista`} value={t.idList} onchange={e => void mover(t, e.currentTarget.value)}>{#each listas as destino (destino.id)}<option value={destino.id}>{destino.name}</option>{/each}</select>
                </div>
              {/if}
            </article>
          {/each}
        </section>
      {/each}
    {/if}
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
</section>

<style>
  .proveedor{display:grid;gap:12px}.proveedor p{margin:0;color:var(--txt2);font-size:var(--f-sec);line-height:1.5}.proveedor label{display:grid;gap:5px;font-size:var(--f-sec)}
  input,textarea,select{min-width:0;padding:8px;border:1px solid var(--linea2);border-radius:8px;background:var(--campo);color:var(--txt);font:inherit}textarea{resize:vertical}.cabecera,.acciones{display:flex;align-items:center;flex-wrap:wrap;gap:8px}.cabecera strong{margin-right:auto}
  form{display:grid;gap:8px;padding:12px;border:1px solid var(--linea);border-radius:10px}.lista{display:grid;gap:8px}.lista h3{margin:4px 0;font-size:.9rem}article{display:grid;gap:7px;padding:10px;border:1px solid var(--linea);border-radius:9px;background:var(--panel-2)}article strong{overflow-wrap:anywhere}
  @media(prefers-reduced-motion:reduce){*{scroll-behavior:auto}}
</style>
