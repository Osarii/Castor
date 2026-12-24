<script lang="ts">
  import { abrirTrabajo, avisos, avisosPendientes, dispositivos, resolverAvisoActual, solicitarPermisoNotificaciones } from '$lib/estado';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import FiguraCamino from '$lib/modulos/ajustes/dibujo/FiguraCamino.svelte';
  import { seisLados } from '$lib/modulos/ajustes/dibujo/piezas';
  import { contarAvisosResueltos } from './trabajosPaginaModelo';

  let { cargando, alActualizar }: { cargando: boolean; alActualizar: () => void } = $props();
  const pendientes = $derived(avisosPendientes());
  const resueltos = $derived(avisos.lista.filter(a => a.resuelto));
  const permisos = { granted: 'Permitidas', denied: 'Sin permiso', default: 'Sin pedir', no_soportado: 'No disponibles' };
  let procesandoId = $state<string | null>(null);

  async function responder(avisoId: string, accionId: string) {
    if (!dispositivos.escritorioConectado || procesandoId) return;
    procesandoId = avisoId;
    const res = await resolverAvisoActual(avisoId, accionId);
    procesandoId = null;
    if (res && accionId === 'ver') abrirTrabajo(res.trabajoId);
  }
</script>

{#snippet dibujo(ancho: number)}
  <FiguraCamino {ancho} numero={avisos.cargado ? pendientes.length : ''}
    lados={seisLados(avisos.cargado && !pendientes.length ? 'lista' : 'pendiente', Object.fromEntries(pendientes.slice(0, 6).map((_, i) => [i, 'atencion' as const])))}
    filas={pendientes.length ? pendientes.slice(0, 3).map(a => ({ titulo: a.cliente, dice: a.cuando, tono: 'corte' as const })) : [{ titulo: avisos.cargado ? 'Al día' : 'Sin dato', dice: avisos.cargado ? 'Nada espera tu respuesta' : cargando ? 'Leyendo…' : 'No se pudieron leer', tono: avisos.cargado ? 'luz' : 'quieto' }]} />
{/snippet}

<PantallaAjuste {dibujo} encabezado="Avisos de tus trabajos" alerta={!!avisos.error} ocupado={cargando} mal={pendientes.length > 0} estado={!avisos.cargado ? undefined : pendientes.length ? 'Te necesita' : 'Al día'}
  titulo={!avisos.cargado ? avisos.error ? 'No se pudieron leer los avisos' : 'Leyendo tus avisos' : pendientes.length === 1 ? 'Una decisión te espera' : pendientes.length ? `${pendientes.length} decisiones te esperan` : 'No hay decisiones pendientes'}
  detalle={avisos.error || 'Llegan cuando se agotan las reparaciones, cuando un cliente aprueba o cuando falta una respuesta.'}
  datos={avisos.cargado ? [['Pendientes', String(pendientes.length)], ['Resueltos', String(contarAvisosResueltos(avisos.lista))], ['Notificaciones', permisos[avisos.permisoSistema]]] : []}>
  {#snippet acciones()}<button type="button" class="aj-b grande suelto" disabled={cargando} onclick={alActualizar}>{avisos.error ? 'Reintentar' : 'Actualizar'}</button>{/snippet}
  {#if !dispositivos.escritorioConectado}<p class="aj-aviso mal" role="status">Sin conexión con el escritorio. Podés leer tus avisos; para responder hay que reconectar.</p>{/if}
  {#each pendientes as a (a.id)}
    <LineaAjuste mal titulo={a.titulo} detalle={a.detalle}>
      {#snippet control()}
        {#each a.acciones.slice(0, 2) as ac (ac.id)}<button type="button" class="aj-b" class:lleno={ac.primaria} disabled={!dispositivos.escritorioConectado || procesandoId === a.id} onclick={() => responder(a.id, ac.id)}>{ac.etiqueta}</button>{/each}
      {/snippet}
      <p class="aj-aviso">{a.cliente} · {a.cuando}{a.tipo === 'reparaciones' ? ' · 3 de 3 reparaciones usadas, el trabajo está en pausa' : ''}</p>
    </LineaAjuste>
  {/each}
  {#if avisos.permisoSistema === 'default'}
    <LineaAjuste titulo="Notificaciones del sistema" detalle="Todavía no diste permiso.">
      {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" onclick={solicitarPermisoNotificaciones}>Permitir</button>{/snippet}
    </LineaAjuste>
  {:else if avisos.permisoSistema !== 'granted'}
    <LineaAjuste titulo="Notificaciones del sistema" detalle="No están disponibles acá. Los avisos nuevos se ven dentro de Quimera." />
  {/if}
  {#each resueltos as r (r.id)}<LineaAjuste titulo={r.titulo} detalle={[r.cliente, r.resolucion].filter(Boolean).join(' · ')} />{/each}
</PantallaAjuste>
