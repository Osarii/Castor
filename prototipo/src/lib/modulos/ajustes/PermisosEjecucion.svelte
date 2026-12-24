<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { plegable } from '$lib/ui/transicion';
  import { leerModoPredeterminado, guardarModoPredeterminado } from '$lib/modulos/permisos/servicio';
  import { CONFIRMACION_COMPLETO, DESCRIPCIONES, LIMITACION_MOTOR, NOMBRES, type ModoPermisos } from '$lib/modulos/permisos/modelo';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import SelectorAjuste from './SelectorAjuste.svelte';
  import Camino from './dibujo/Camino.svelte';
  import { seisLados } from './dibujo/piezas';

  let modo = $state(leerModoPredeterminado());
  let errorModo = $state('');
  let cargando = $state(true), guardando = $state(false);
  let errorLectura = $state(''), errorAjuste = $state('');
  let fases = $state<number>();
  let chatNuevo = $state(true);
  const listo = $derived(!cargando && !errorLectura && !guardando);

  function elegirModo(valor: ModoPermisos) {
    if (valor === 'completo' && !window.confirm(CONFIRMACION_COMPLETO)) return;
    try { guardarModoPredeterminado(valor); modo = valor; errorModo = ''; }
    catch { errorModo = 'No se pudo guardar el permiso en esta compu. Probá otra vez.'; }
  }
  async function cargar() {
    cargando = true; errorLectura = '';
    const [limite, chat] = await Promise.allSettled([invoke<number>('concurrencia_fases_global'), invoke<boolean>('ajuste_chat_nuevo')]);
    if (limite.status === 'fulfilled') fases = limite.value;
    if (chat.status === 'fulfilled') chatNuevo = chat.value;
    if (limite.status === 'rejected' || chat.status === 'rejected') errorLectura = 'No se pudieron leer los ajustes de ejecución.';
    cargando = false;
  }
  onMount(() => { void cargar(); });
  async function cambiarFases(maximo: number) {
    guardando = true; errorAjuste = '';
    try { await invoke('guardar_concurrencia_fases_global', { maximo }); fases = maximo; }
    catch (e) { errorAjuste = `No se pudo guardar. ${String(e)}`; }
    finally { guardando = false; }
  }
  async function cambiarChat(e: Event & { currentTarget: HTMLInputElement }) {
    const campo = e.currentTarget, activo = campo.checked;
    guardando = true; errorAjuste = '';
    try { await invoke('guardar_ajuste_chat_nuevo', { activo }); chatNuevo = activo; }
    catch (error) { campo.checked = chatNuevo; errorAjuste = `No se pudo guardar. ${String(error)}`; }
    finally { guardando = false; }
  }
</script>

{#snippet dibujo(ancho: number)}
  {@const chico = ancho < 480}
  {@const x = chico ? 104 : 168}
  <div class="plano">
    <svg width={ancho} height="236" aria-hidden="true">
      {#each [0, 1, 2, 3] as i (i)}
        {@const y = 28 + i * 60}
        {@const y0 = 118 + (i - 1.5) * 24}
        <Camino puntos={[[x, y0], [x + 8 + Math.abs(y - y0) * .7, y], [ancho - 14, y]]} tono={fases && i < fases ? 'luz' : 'quieto'} retraso={1 + i * .35} />
      {/each}
    </svg>
    <div class="figura" style:width="{chico ? 92 : 148}px"><FiguraProyecto lados={seisLados(fases ? 'lista' : 'pendiente')} cambia /></div>
    {#each [0, 1, 2, 3] as i (i)}<span style:top="{36 + i * 60}px" style:left="{x + 60}px" class:viva={!!fases && i < fases}>{fases && i < fases ? `Fase ${i + 1}` : 'Libre'}</span>{/each}
  </div>
{/snippet}

<PantallaAjuste titulo={cargando ? 'Leyendo los ajustes' : errorLectura ? 'No se pudo leer la ejecución' : fases === 1 ? 'Una fase por vez' : `Hasta ${fases} fases a la vez`} {dibujo}
  detalle={errorLectura || 'Cada objetivo puede poner un máximo más bajo.'} alerta={!!errorLectura} encabezado="Ejecución" estado={fases ? `${fases} de 4` : undefined} ocupado={cargando || guardando}>
  {#snippet acciones()}
    {#if errorLectura}<button type="button" class="aj-b grande" onclick={cargar}>Reintentar</button>
    {:else}<SelectorAjuste etiqueta="Fases a la vez" valor={String(fases ?? '')} opciones={['1', '2', '3', '4'].map(n => [n, n] as const)} disabled={!listo} elegir={n => cambiarFases(Number(n))} />{/if}
  {/snippet}
  {#if errorAjuste}<p class="aj-aviso mal" role="alert">{errorAjuste}</p>{/if}
  <LineaAjuste titulo="Permiso para tareas nuevas" detalle={DESCRIPCIONES[modo]}>
    {#snippet control()}<SelectorAjuste etiqueta="Permiso para tareas nuevas" valor={modo} opciones={(['estricto', 'medio', 'completo'] as const).map(m => [m, NOMBRES[m]] as const)} elegir={elegirModo} />{/snippet}
    {#if errorModo}<p class="aj-aviso mal" role="alert">{errorModo}</p>{/if}
    <p class="aj-aviso">Las tareas que ya existen conservan su permiso. Se cambia desde su resumen, en pausa y sin entregas.</p>
    <details use:plegable><summary>Alcance y límites</summary><p class="aj-aviso">{LIMITACION_MOTOR}</p></details>
  </LineaAjuste>
  <LineaAjuste titulo="Abrir un chat nuevo cuando la conversación crece" detalle="Codex puede seguir en otro chat al terminar un paso del plan.">
    {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" checked={chatNuevo} disabled={!listo} onchange={cambiarChat} />{/snippet}
  </LineaAjuste>
</PantallaAjuste>

<style>
  .plano { position:relative; }
  svg { display:block; overflow:visible; }
  .figura { position:absolute; left:0; top:118px; transform:translateY(-50%); }
  span { position:absolute; margin-inline-start:14px; font-size:14px; color:var(--txt2); }
  span.viva { color:var(--txt); font-weight:600; }
  summary { padding:8px 0 2px; font-size:14px; font-weight:600; color:var(--txt2); cursor:default; }
  summary:hover { color:var(--txt); }
  summary:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
</style>
