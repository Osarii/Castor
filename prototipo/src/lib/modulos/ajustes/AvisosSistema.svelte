<script lang="ts">
  import { onMount } from 'svelte';
  import { isPermissionGranted } from '@tauri-apps/plugin-notification';
  import { avisosActivos, fijarAvisosActivos, permisoAvisos as pedirPermisoAvisos } from '$lib/servicios/vigilanteAvisos';
  import { desde } from '$lib/ui/movimiento';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import Camino from './dibujo/Camino.svelte';
  import { seisLados } from './dibujo/piezas';

  let avisos = $state(avisosActivos());
  let permitidos = $state<boolean | null>(null);
  let comprobando = $state(true);
  async function comprobar() {
    comprobando = true;
    try { permitidos = await isPermissionGranted(); } catch { permitidos = null; }
    comprobando = false;
  }
  onMount(() => { void comprobar(); });
  async function cambiar(e: Event & { currentTarget: HTMLInputElement }) {
    avisos = e.currentTarget.checked;
    fijarAvisosActivos(avisos);
    if (avisos) permitidos = await pedirPermisoAvisos();
  }
  const sinPermiso = $derived(avisos && permitidos === false);
  const llegan = $derived(avisos && permitidos !== false);
  const ejemplos = [
    { titulo: 'Un proyecto te necesita', texto: 'La revisión quedó incompleta. Falta un paso tuyo.', rojo: true },
    { titulo: 'Fase terminada', texto: 'Pasó la revisión y sigue la próxima.', rojo: false },
    { titulo: 'Objetivo terminado', texto: 'Todas sus fases quedaron listas.', rojo: false },
  ];
  const llegar = (nodo: HTMLElement) => {
    const marcha = desde([...nodo.children] as HTMLElement[], { x: 70, opacidad: 0 }, { dur: .5, retraso: .2, escalonar: .1, curva: 'expo.out' });
    return { destroy: marcha.matar };
  };
</script>

{#snippet dibujo(ancho: number)}
  <div class="reparto" class:chico={ancho < 560}>
    {#if ancho >= 560}
      <svg width="200" height="262" aria-hidden="true">
        <Camino puntos={[[110, 105], [126, 105], [150, 45], [190, 45]]} tono={llegan ? 'rojo' : 'quieto'} />
        <Camino puntos={[[118, 131], [190, 131]]} tono={llegan ? 'luz' : 'quieto'} retraso={1.5} />
        <Camino puntos={[[110, 157], [126, 157], [150, 217], [190, 217]]} tono={llegan ? 'luz' : 'quieto'} retraso={2} />
      </svg>
      <div class="origen"><FiguraProyecto lados={seisLados(llegan ? 'lista' : 'pendiente')} tamano={98} cambia /></div>
    {/if}
    {#if llegan}
      <ul use:llegar>
        {#each ejemplos as e (e.titulo)}<li><FiguraProyecto lados={seisLados('lista', e.rojo ? { 2: 'atencion' } : {})} tamano={40} /><p><strong>{e.titulo}</strong><span>{e.texto}</span></p></li>{/each}
      </ul>
    {:else}<p class="nada">Así no te llega nada.</p>{/if}
  </div>
{/snippet}

<PantallaAjuste titulo={sinPermiso ? 'El sistema no deja pasar los avisos' : avisos ? 'Quimera te avisa' : 'Todo en silencio'} {dibujo}
  detalle={sinPermiso ? 'El ajuste está activado, pero falta el permiso.' : avisos ? 'Cuando algo termina o te necesita.' : 'Vas a tener que abrir Quimera para enterarte.'}
  encabezado="Así te llegan" estado={sinPermiso ? 'Falta el permiso' : avisos ? 'Activados' : 'Apagados'} mal={sinPermiso}>
  {#snippet acciones()}{#if sinPermiso}<button type="button" class="aj-b grande lleno" onclick={async () => { permitidos = await pedirPermisoAvisos(); }}>Pedir permiso</button>{/if}{/snippet}
  <LineaAjuste titulo="Mostrar avisos" detalle="Cuando una fase o un objetivo termine o necesite atención.">
    {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" checked={avisos} onchange={cambiar} />{/snippet}
  </LineaAjuste>
  <LineaAjuste titulo="Permiso del sistema" mal={sinPermiso}
    detalle={comprobando ? 'Comprobando…' : permitidos === null ? 'No se pudo comprobar.' : permitidos ? 'Concedido.' : 'Si no aparece la ventana, activalo en los Ajustes del sistema.'}>
    {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b suelto" disabled={comprobando} onclick={comprobar}>Comprobar</button>{/snippet}
  </LineaAjuste>
</PantallaAjuste>

<style>
  .reparto { position:relative; display:grid; grid-template-columns:200px minmax(0,1fr); min-height:262px; }
  .reparto.chico { grid-template-columns:minmax(0,1fr); }
  svg { display:block; overflow:visible; }
  .origen { position:absolute; left:2px; top:82px; }
  ul { display:grid; align-content:space-between; gap:12px; margin:0; padding:4px 0 8px; list-style:none; }
  li { display:flex; align-items:center; gap:14px; min-height:74px; box-sizing:border-box; padding:10px 20px; background:var(--aj-pieza); clip-path:polygon(12px 0,100% 0,100% calc(100% - 16px),calc(100% - 10px) 100%,0 100%,0 18px); }
  li:nth-child(2) { margin-inline-end:34px; }
  li:nth-child(3) { margin-inline-end:68px; }
  li p { min-width:0; margin:0; }
  li strong { display:block; font-size:16px; font-weight:600; }
  li span { font-size:14px; color:var(--txt2); }
  .nada { place-self:center; margin:0; color:var(--txt2); }
</style>
