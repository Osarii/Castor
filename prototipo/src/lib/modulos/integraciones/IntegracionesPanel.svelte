<script module lang="ts">
  import type { Snippet } from 'svelte';
  import type { NombreIcono } from '$lib/iconos';

  export type FilaComplemento = {
    id: string;
    nombre: string;
    icono: NombreIcono;
    conectado?: boolean;
    estado: string;
    accion: string;
    atencion?: boolean;
    bloqueada?: boolean;
    alAbrir?: () => void;
  };
  export type GrupoComplementos = {
    filas: FilaComplemento[];
    detalle: Snippet<[string]>;
    actualizar: () => void;
    actualizando: boolean;
    avisos: Snippet;
  };
</script>

<script lang="ts">
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { onMount } from 'svelte';
  import CentroNotificaciones from '$lib/ui/notificaciones/CentroNotificaciones.svelte';
  import TrelloPanel from './trello/TrelloPanel.svelte';
  import GmailPanel from './gmail/GmailPanel.svelte';
  import SpotifyPanel from './spotify/SpotifyPanel.svelte';
  import { integraciones, mensajeSeguro } from './comun/servicio';
  import type { EstadoIntegracion, Proveedor } from './comun/tipos';
  import { notificar } from '$lib/ui/notificaciones/estado.svelte';
  let { contenido }: { contenido: Snippet<[GrupoComplementos]> } = $props();
  let estados = $state<EstadoIntegracion[]>([]);
  let cargando = $state(false), error = $state('');
  const proveedores = [{ id: 'trello', nombre: 'Trello', icono: 'mosaico' }, { id: 'gmail', nombre: 'Gmail', icono: 'enviar' }, { id: 'spotify', nombre: 'Spotify', icono: 'onda' }] as const;
  const conectado = (proveedor: Proveedor) => estados.find(e => e.proveedor === proveedor)?.conectado ?? false;
  const filas = $derived<FilaComplemento[]>(proveedores.map(({ id, nombre, icono }) => {
    const lista = conectado(id);
    const conocida = estados.some(fila => fila.proveedor === id);
    return {
      id, nombre, icono, conectado: lista,
      estado: conocida ? (lista ? 'Conectado' : 'Sin conectar') : cargando ? 'Consultando…' : 'Sin confirmar',
      accion: conocida && !lista ? 'Conectar' : 'Abrir',
    };
  }));
  onMount(() => void actualizar());

  async function actualizar() {
    cargando = true; error = '';
    try { estados = await integraciones.estado(); }
    catch (e) { error = mensajeSeguro(e, 'integraciones'); }
    finally { cargando = false; }
  }
  async function desconectar(proveedor: Proveedor) {
    if (!confirm(`¿Desconectar ${proveedor}? El acceso guardado se quitará del llavero de este dispositivo.`)) return;
    cargando = true; error = '';
    try { await integraciones.desconectar(proveedor); await actualizar(); notificar('informacion', `${proveedor} quedó desconectado.`); }
    catch (e) { error = mensajeSeguro(e, proveedor); }
    finally { cargando = false; }
  }
</script>

{#snippet detalle(id: string)}
  {#if id === 'trello'}<TrelloPanel conectado={conectado('trello')} onCambio={actualizar} />
  {:else if id === 'gmail'}<GmailPanel conectado={conectado('gmail')} onCambio={actualizar} />
  {:else if id === 'spotify'}<SpotifyPanel conectado={conectado('spotify')} onCambio={actualizar} />{/if}
  {#if conectado(id as Proveedor)}
    <BotonPagina tamano="fila" variante="discreto" disabled={cargando} onclick={() => void desconectar(id as Proveedor)}>Desconectar</BotonPagina>
  {/if}
  <p>Las credenciales se guardan en el llavero del sistema. Quimera pide confirmación antes de modificar datos.</p>
{/snippet}

{#snippet avisos()}
  {#if cargando}<p role="status">Consultando Gmail, Trello y Spotify…</p>{/if}
  {#if error}<p role="alert">{error} Probá «Actualizar estado» de nuevo.</p>{/if}
{/snippet}

{@render contenido({ filas, detalle, actualizar, actualizando: cargando, avisos })}
<CentroNotificaciones />

<style>
  p { margin:0; color:var(--txt2); overflow-wrap:anywhere; }
  [role='alert'] { color:var(--hoy-rojo-texto); }
</style>
