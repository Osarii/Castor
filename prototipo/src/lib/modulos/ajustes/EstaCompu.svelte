<script lang="ts">
  import { onMount } from 'svelte';
  import { CLAVE_ATAJO, CLAVE_ERROR_ATAJO, guardarLocal, leerLocal, registrarAtajo } from '$lib/shell/escritorio.svelte';
  import { atajoDeTecla, teclasDeAtajo } from '$lib/shell/ajustesMenuModelo';
  import { desde } from '$lib/ui/movimiento';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import Camino from './dibujo/Camino.svelte';
  import { seisLados } from './dibujo/piezas';

  const id = $props.id();
  let atajo = $state(leerLocal(CLAVE_ATAJO) ?? 'Ctrl+Alt+Space');
  let problema = $state(leerLocal(CLAVE_ERROR_ATAJO) ?? '');
  let borrador = $state('');
  let editando = $state(false);
  let guardandoAtajo = $state(false);
  let campo = $state<HTMLInputElement>();
  let inicio = $state<boolean>();
  let guardando = $state(false);
  let error = $state('');
  const teclas = $derived(teclasDeAtajo(atajo));
  $effect(() => { if (editando) campo?.focus(); });

  async function leerInicio() {
    try { inicio = await (await import('@tauri-apps/plugin-autostart')).isEnabled(); error = ''; }
    catch (e) { error = `No se pudo consultar el inicio de sesión. ${String(e)}`; }
  }
  onMount(() => { void leerInicio(); });

  async function cambiarInicio(evento: Event & { currentTarget: HTMLInputElement }) {
    const control = evento.currentTarget;
    guardando = true;
    try {
      const { enable, disable, isEnabled } = await import('@tauri-apps/plugin-autostart');
      await (inicio ? disable() : enable());
      inicio = await isEnabled();
      error = '';
    } catch (e) { error = `No se pudo guardar el inicio de sesión. ${String(e)}`; }
    finally { guardando = false; control.checked = inicio === true; }
  }

  async function guardarAtajo(valor: string) {
    guardandoAtajo = true;
    guardarLocal(CLAVE_ATAJO, valor);
    atajo = valor;
    problema = await registrarAtajo(valor);
    guardandoAtajo = false;
    if (!problema) editando = false;
  }
  function capturar(e: KeyboardEvent) {
    // Copiar, pegar y deshacer siguen siendo del campo.
    if (e.metaKey && !e.ctrlKey && !e.altKey && /^Key[ACVXZ]$/.test(e.code)) return;
    if (e.key === 'Escape') { e.stopPropagation(); editando = false; return; }
    const combinacion = atajoDeTecla(e);
    if (!combinacion) return;
    e.preventDefault();
    e.stopPropagation();
    borrador = combinacion;
  }
  const caer = (nodo: HTMLElement) => {
    const marcha = desde([...nodo.querySelectorAll<HTMLElement>('kbd')], { y: -60, rotarX: 45, perspectiva: 900, opacidad: 0 }, { dur: .42, retraso: .2, escalonar: .08, curva: 'power2.in' });
    return { destroy: marcha.matar };
  };
</script>

{#snippet dibujo(ancho: number)}
  <div class="mesa" class:chica={ancho < 560}>
    {#if teclas.length}
      {#key atajo}<div class="teclas" use:caer>{#each teclas as tecla, i (i)}<kbd class:larga={tecla.length > 5}>{tecla}</kbd>{/each}</div>{/key}
      {#if ancho >= 560}<svg width="120" height="96" aria-hidden="true"><Camino puntos={[[8, 74], [34, 74], [60, 48], [110, 48]]} tono={problema ? 'corte' : 'luz'} /></svg>{/if}
      <div class="llega"><FiguraProyecto lados={seisLados('lista', problema ? { 2: 'atencion' } : {})} tamano={92} cambia /></div>
    {:else}
      <p>Elegí una combinación para llamarla desde cualquier app.</p>
    {/if}
  </div>
{/snippet}

<PantallaAjuste titulo={problema ? 'El atajo no quedó activo' : atajo ? 'Llamala desde cualquier app' : 'Sin atajo para llamarla'} {dibujo} ocupado={guardandoAtajo}
  detalle={problema ? 'Puede que otra app ya use esas teclas. Probá con otras.' : atajo ? 'Apretá estas teclas juntas y Quimera aparece.' : 'Solo se abre desde su ícono.'} alerta={!!problema}
  encabezado="Atajo global" estado={problema ? 'Sin activar' : atajo ? 'Activo' : 'Apagado'} mal={!!problema}>
  {#snippet acciones()}
    <button type="button" class="aj-b grande" aria-expanded={editando} aria-controls={`${id}-forma`} onclick={() => { borrador = atajo; editando = !editando; }}>{editando ? 'Cancelar' : atajo ? 'Cambiar atajo' : 'Elegir atajo'}</button>
    {#if atajo}<button type="button" class="aj-b grande suelto" disabled={guardandoAtajo} onclick={() => guardarAtajo('')}>Quitar</button>{/if}
  {/snippet}
  {#if editando || problema}
    <LineaAjuste titulo="Atajo nuevo" detalle="Apretá las teclas dentro del campo, o escribilas así: Ctrl+Alt+Space.">
      {#if editando}
        <form id={`${id}-forma`} class="aj-forma" onsubmit={e => { e.preventDefault(); void guardarAtajo(borrador.trim()); }}>
          <input class="aj-campo" type="text" aria-label="Atajo" autocomplete="off" spellcheck="false" bind:this={campo} bind:value={borrador} onkeydown={capturar} />
          <button type="submit" class="aj-b lleno" disabled={guardandoAtajo || !borrador.trim()}>{guardandoAtajo ? 'Guardando…' : 'Guardar'}</button>
        </form>
      {/if}
      {#if problema}<p class="aj-aviso mal seleccionable" role="alert">{problema}</p>{/if}
    </LineaAjuste>
  {/if}
  <LineaAjuste titulo="Abrir al iniciar sesión" detalle="Queda lista cuando prendés la compu.">
    {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" checked={inicio === true} disabled={inicio === undefined || guardando} onchange={cambiarInicio} />{/snippet}
    {#if error}<p class="aj-aviso mal" role="alert">{error} <button type="button" class="aj-b" onclick={leerInicio}>Reintentar</button></p>{/if}
  </LineaAjuste>
</PantallaAjuste>

<style>
  .mesa { display:flex; align-items:center; justify-content:center; gap:14px; min-height:220px; }
  .mesa.chica { flex-direction:column; gap:30px; }
  .mesa p { margin:0; color:var(--txt2); }
  .teclas { display:flex; flex-wrap:wrap; justify-content:center; gap:14px; }
  svg { flex:none; overflow:visible; }
  kbd { position:relative; display:grid; place-items:end start; box-sizing:border-box; width:92px; height:96px; margin-bottom:14px; padding:14px 15px; border-radius:9px; background:var(--figura-lista); color:var(--hoy-sobre-lleno); box-shadow:0 14px 0 var(--aj-costado),0 24px 26px var(--aj-sombra); font:600 18px var(--sans); overflow-wrap:anywhere; }
  kbd.larga { width:176px; }
  .chica kbd { width:72px; height:76px; padding:10px; font-size:15px; }
  .chica kbd.larga { width:120px; }
</style>
