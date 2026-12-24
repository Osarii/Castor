<script lang="ts">
  import { dispositivos, irVistaTrabajos } from '$lib/estado';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import type { TelefonoVinculado } from '$lib/servicios/iphone';
  import { enTauri } from '$lib/util/tauri';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import Anillo from '$lib/modulos/ajustes/dibujo/Anillo.svelte';
  import Camino from '$lib/modulos/ajustes/dibujo/Camino.svelte';
  import { seisLados } from '$lib/modulos/ajustes/dibujo/piezas';
  import { ultimaVez } from './iphoneModelo';
  import { contarEquiposEnLinea } from './trabajosPaginaModelo';

  let { cargando, error, iphones, reintentar }: { cargando: boolean; error: string; iphones: TelefonoVinculado[]; reintentar: () => Promise<void> } = $props();
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'long' });
  const equipos = $derived(enTauri() ? dispositivos.lista : []);
  type Equipo = { clave: string; nombre: string; tipo: string; dice: string; enLinea: boolean; telefono: boolean; detalle?: string };
  const todos = $derived<Equipo[]>([
    ...iphones.map(t => ({ clave: `iphone:${t.id}`, nombre: t.nombre, tipo: 'iPhone', dice: ultimaVez(t.visto_en), enLinea: true, telefono: true, detalle: `Vinculado el ${fecha.format(new Date(t.vinculado_en * 1000))}.` })),
    ...authFde.dispositivosReales.map(d => ({ clave: `movil:${d.id}`, nombre: d.nombre, tipo: 'Teléfono', dice: 'Vinculado', enLinea: true, telefono: true, detalle: Number.isFinite(Date.parse(d.vinculado)) ? `Vinculado el ${fecha.format(new Date(d.vinculado))}.` : undefined })),
    ...equipos.map(d => ({ clave: `equipo:${d.id}`, nombre: d.nombre, tipo: d.sistema === 'mac' ? 'Mac' : d.sistema === 'windows' ? 'Windows' : 'Teléfono', dice: d.enLinea ? 'En línea' : 'Sin conexión', enLinea: d.enLinea, telefono: false, detalle: d.detalle })),
  ]);
  let elegido = $state('');
  const actual = $derived(todos.find(d => d.clave === elegido) ?? todos[0]);
  const telefonos = $derived(todos.filter(d => d.telefono).length);
  const falla = $derived(error || (enTauri() ? dispositivos.error : null) || '');
  const titulo = $derived(!todos.length ? cargando ? 'Buscando tus dispositivos' : falla ? 'No se pudieron leer los dispositivos' : 'Todavía no hay dispositivos'
    : todos.length === 1 ? 'Un dispositivo en tu cuenta' : `${todos.length} dispositivos en tu cuenta`);
</script>

{#snippet dibujo(ancho: number)}
  {@const angosto = ancho < 520}
  {@const alto = Math.max(236, todos.length * 70 + 20)}
  {@const cx = angosto ? ancho / 2 : 112}
  {@const cy = angosto ? 110 : alto / 2}
  {@const y = (i: number) => cy + (i - (todos.length - 1) / 2) * 70}
  {@const y0 = (i: number) => cy + (i - (todos.length - 1) / 2) * Math.min(40, 120 / Math.max(1, todos.length))}
  <div class="plano" style:min-height={angosto ? undefined : `${alto}px`}>
    <svg width={ancho} height={angosto ? 220 : alto} aria-hidden="true">
      <Anillo {cx} {cy} radio={86} />
      {#if !angosto}{#each todos as d, i (d.clave)}<Camino puntos={[[222, y0(i)], [234 + Math.abs(y(i) - y0(i)) * .7, y(i)], [ancho - 14, y(i)]]} tono={d.enLinea ? 'luz' : 'quieto'} retraso={1 + i * .35} />{/each}{/if}
    </svg>
    <div class="figura" style:left="{cx}px" style:top="{cy}px"><FiguraProyecto lados={todos.length ? [...todos.map(d => d.enLinea ? 'lista' as const : 'pendiente' as const), ...seisLados('pendiente')].slice(0, Math.max(6, Math.min(12, todos.length))) : seisLados('pendiente')} cambia centro={!!todos.length} entra presenta="ajustes:dispositivos" /><b>{todos.length || ''}</b></div>
    <div class="equipos" class:angosto role="group" aria-label="Dispositivos">
      {#each todos as d, i (d.clave)}
        <button type="button" aria-pressed={actual?.clave === d.clave} style:top={angosto ? undefined : `${y(i) - 32}px`} style:width={angosto ? undefined : `${ancho - 330}px`} onclick={() => elegido = d.clave}><strong>{d.nombre}</strong><span>{d.tipo} · {d.dice}</span></button>
      {/each}
    </div>
  </div>
{/snippet}

<PantallaAjuste {titulo} {dibujo} encabezado="Dispositivos" alerta={!!falla} ocupado={cargando}
  detalle={falla || (todos.length || cargando ? undefined : 'Vinculá un teléfono con un código.')}
  datos={todos.length ? [['Teléfonos', String(telefonos)], ['Compus', enTauri() ? String(equipos.length) : 'Sin dato'], ['Compus en línea', enTauri() ? String(contarEquiposEnLinea(equipos)) : 'Sin dato']] : []}>
  {#snippet acciones()}
    <button type="button" class="aj-b grande" class:lleno={!todos.length && !cargando} onclick={() => irVistaTrabajos('vincular')}>Vincular teléfono</button>
    <button type="button" class="aj-b grande suelto" disabled={cargando} onclick={reintentar}>{falla ? 'Reintentar' : 'Actualizar'}</button>
  {/snippet}
  {#if actual}
    <LineaAjuste titulo={actual.nombre} detalle={[`${actual.tipo}.`, `${actual.dice}.`, actual.detalle].filter(Boolean).join(' ')}>
      {#snippet control(id, ayuda)}{#if actual.telefono}<button {id} aria-describedby={ayuda} type="button" class="aj-b" onclick={() => irVistaTrabajos('vincular')}>Administrar vínculos</button>{/if}{/snippet}
    </LineaAjuste>
  {/if}
</PantallaAjuste>

<style>
  .plano { position:relative; }
  svg { display:block; overflow:visible; }
  .figura { position:absolute; display:grid; place-items:center; width:158px; transform:translate(-50%,-50%); }
  .figura > :global(*) { grid-area:1/1; }
  b { font:700 46px/1 var(--titulo); color:var(--hoy-titulo); }
  .equipos button { position:absolute; left:276px; display:grid; justify-items:start; gap:13px; height:auto; padding:0; border-radius:0; font:400 14px/1.4 var(--sans); text-align:start; color:var(--txt2); }
  strong { max-width:100%; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; font-size:16px; font-weight:600; line-height:22px; color:var(--txt); }
  .equipos span { padding-bottom:3px; border-bottom:3px solid transparent; }
  .equipos button:hover span { border-color:var(--aj-hilo); } .equipos button[aria-pressed='true'] span { border-color:var(--hoy-titulo); }
  .equipos button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .angosto { display:grid; gap:12px; margin-top:12px; } .equipos.angosto button { position:static; gap:0; }
</style>
