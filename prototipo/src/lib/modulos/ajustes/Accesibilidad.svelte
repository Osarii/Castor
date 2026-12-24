<script lang="ts">
  import { onMount } from 'svelte';
  import { accesibilidad, almacenamientoAccesibilidad, actualizarAccesibilidad, iniciarAccesibilidad, restablecerAccesibilidad } from '$lib/estado/accesibilidad.svelte';
  import { TAMANIOS_TEXTO, type ModoColor } from '$lib/estado/accesibilidad';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import Camino from './dibujo/Camino.svelte';

  onMount(iniciarAccesibilidad);
  const estados = [['trabajando', 'Trabajando'], ['hecha', 'Completada'], ['dormida', 'En pausa'], ['necesita', 'Te necesita'], ['error', 'Error']] as const;
  const colores: Record<ModoColor, string> = { normal: 'Colores estándar', 'rojo-verde': 'Dificultad con rojo y verde', 'azul-amarillo': 'Dificultad con azul y amarillo', 'sin-color': 'Estados sin color' };
  const indice = $derived(TAMANIOS_TEXTO.findIndex(t => t === accesibilidad.texto));
  const cambios = $derived(accesibilidad.texto !== 100 || accesibilidad.colores !== 'normal' || accesibilidad.reducirMovimiento);
  function escalar(paso: number) {
    const texto = TAMANIOS_TEXTO[indice + paso];
    if (texto !== undefined) actualizarAccesibilidad({ texto });
  }
</script>

{#snippet dibujo(ancho: number)}
  <ul class:chico={ancho < 560} aria-label="Muestra de los estados">
    {#each estados as [estado, nombre] (estado)}<li class={estado}><i><IconoEstado {estado} /></i><span>{nombre}</span></li>{/each}
    {#if ancho >= 560}<li class="piso" aria-hidden="true"><svg width={ancho} height="20"><Camino puntos={[[8, 10], [ancho - 14, 10]]} tono={accesibilidad.reducirMovimiento ? 'firme' : 'luz'} /></svg></li>{/if}
  </ul>
{/snippet}

<PantallaAjuste {dibujo} encabezado="Así se ven los estados" estado={cambios ? 'A tu medida' : 'Estándar'}
  titulo={`Texto al ${accesibilidad.texto} %`} detalle={`${colores[accesibilidad.colores]}. ${accesibilidad.reducirMovimiento ? 'Casi nada se mueve.' : 'Con movimiento.'}`}>
  {#snippet acciones()}
    <button type="button" class="aj-b grande" aria-label="Reducir tamaño del texto" disabled={indice === 0} onclick={() => escalar(-1)}>A−</button>
    <button type="button" class="aj-b grande" aria-label="Aumentar tamaño del texto" disabled={indice === TAMANIOS_TEXTO.length - 1} onclick={() => escalar(1)}>A+</button>
  {/snippet}
  <LineaAjuste titulo="Tamaño del texto">
    {#snippet control(id)}<select {id} class="aj-campo" value={accesibilidad.texto} onchange={e => actualizarAccesibilidad({ texto: Number(e.currentTarget.value) })}>
      {#each TAMANIOS_TEXTO as t (t)}<option value={t}>{t} %{t === 100 ? ' · Estándar' : ''}</option>{/each}
    </select>{/snippet}
  </LineaAjuste>
  <LineaAjuste titulo="Colores de los estados" detalle="Cada estado conserva su ícono y su nombre. Las imágenes no cambian.">
    {#snippet control(id, ayuda)}<select {id} aria-describedby={ayuda} class="aj-campo" value={accesibilidad.colores} onchange={e => actualizarAccesibilidad({ colores: e.currentTarget.value as ModoColor })}>
      {#each Object.entries(colores) as [valor, nombre] (valor)}<option value={valor}>{nombre}</option>{/each}
    </select>{/snippet}
  </LineaAjuste>
  <LineaAjuste titulo="Reducir movimiento y destellos" detalle="Quimera también respeta el ajuste del sistema.">
    {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" checked={accesibilidad.reducirMovimiento} onchange={e => actualizarAccesibilidad({ reducirMovimiento: e.currentTarget.checked })} />{/snippet}
  </LineaAjuste>
  <LineaAjuste titulo="Volver a lo estándar" mal={!almacenamientoAccesibilidad.disponible} detalle={almacenamientoAccesibilidad.disponible ? 'Los cambios se guardan en esta compu.' : 'Los cambios valen hasta que cerrés Quimera: no se pudieron guardar.'}>
    {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" disabled={!cambios} onclick={restablecerAccesibilidad}>Restablecer</button>{/snippet}
  </LineaAjuste>
</PantallaAjuste>

<style>
  ul { position:relative; display:grid; grid-template-columns:repeat(5,minmax(0,1fr)); margin:0; padding:22px 0 6px; list-style:none; }
  ul.chico { grid-template-columns:repeat(2,minmax(0,1fr)); gap:18px; }
  li { display:grid; gap:50px; min-width:0; font-size:1rem; font-weight:600; overflow-wrap:anywhere; }
  .chico li { gap:8px; }
  li i { position:relative; display:block; height:44px; }
  li i > :global(:not(svg)) { position:absolute; left:17px; top:17px; }
  li :global(svg.estado) { width:44px; height:44px; }
  .piso { position:absolute; left:0; top:80px; pointer-events:none; }
  .piso svg { overflow:visible; }
  .necesita { color:var(--atn); } .trabajando { color:var(--traza-en-curso); } .hecha { color:var(--txt2); } .error { color:var(--rojo); } .dormida { color:var(--txt2); }
  li.hecha :global(svg.estado.hecha) { color:inherit; }
  select { max-width:280px; }
</style>
