<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import Icono from './Icono.svelte';
  import type { FilaLateral, GrupoLateral } from './BarraLateral.svelte';
  import { posicionMenuLateral } from './barraLateralModelo';
  import { desplegarAcordeon, porCuadro } from './movimiento';

  let { grupo, activa, abierto, plegado, flotante, alAlternar, alFlotar, elegir, filaDestino }: {
    grupo: GrupoLateral; activa: string; abierto: boolean; plegado: boolean; flotante: boolean;
    alAlternar: (abierto: boolean) => void; alFlotar: (abierto: boolean) => void;
    elegir: (id: string, evento: MouseEvent) => void;
    filaDestino: Snippet<[FilaLateral, boolean, (evento: MouseEvent) => void, (evento: KeyboardEvent) => void]>;
  } = $props();

  const id = $props.id();
  const grupoActivo = $derived(grupo.hijos.some(hijo => hijo.id === activa));
  const expandido = $derived(plegado ? flotante : abierto);
  let contenedor: HTMLElement;
  let padre: HTMLButtonElement;
  let menu = $state<HTMLElement>();
  let animar = false;

  function alternar(siguiente: boolean, puntero = false) {
    if (!siguiente && document.activeElement !== padre && contenedor.contains(document.activeElement)) padre.focus();
    if (plegado) {
      alFlotar(siguiente);
    } else {
      animar = puntero;
      alAlternar(siguiente);
      void tick().then(() => { animar = false; });
    }
  }

  function teclasPadre(e: KeyboardEvent) {
    if (e.altKey || e.metaKey || e.ctrlKey || e.shiftKey) return;
    if (e.key === 'ArrowRight') {
      e.preventDefault();
      if (expandido) contenedor.querySelector<HTMLButtonElement>('button.hija')?.focus();
      else alternar(true);
    } else if (e.key === 'ArrowLeft' || (e.key === 'Escape' && plegado && flotante)) {
      e.preventDefault();
      alternar(false);
    }
  }

  function teclasHija(e: KeyboardEvent) {
    if (e.altKey || e.metaKey || e.ctrlKey || e.shiftKey) return;
    if (e.key !== 'ArrowLeft' && !(plegado && e.key === 'Escape')) return;
    e.preventDefault();
    alternar(false);
  }

  function interaccionFlotante(nodo: HTMLElement) {
    let punteroDentro = false;
    const dentro = (destino: EventTarget | null) => destino instanceof Node && nodo.contains(destino);
    const entrar = (evento: PointerEvent) => {
      if (evento.pointerType !== 'mouse') return;
      punteroDentro = true;
      if (plegado) alFlotar(true);
    };
    const salir = (evento: PointerEvent) => {
      if (evento.pointerType !== 'mouse') return;
      punteroDentro = false;
      if (plegado && !dentro(document.activeElement)) alFlotar(false);
    };
    const enfocar = (evento: FocusEvent) => {
      if (plegado && !dentro(evento.relatedTarget)) alFlotar(true);
    };
    const desenfocar = (evento: FocusEvent) => {
      if (plegado && !punteroDentro && !dentro(evento.relatedTarget)) alFlotar(false);
    };
    nodo.addEventListener('pointerenter', entrar);
    nodo.addEventListener('pointerleave', salir);
    nodo.addEventListener('focusin', enfocar);
    nodo.addEventListener('focusout', desenfocar);
    return { destroy() {
      nodo.removeEventListener('pointerenter', entrar);
      nodo.removeEventListener('pointerleave', salir);
      nodo.removeEventListener('focusin', enfocar);
      nodo.removeEventListener('focusout', desenfocar);
    } };
  }

  $effect(() => {
    const panel = menu;
    if (!plegado || !flotante || !panel) return;
    const ubicar = () => {
      const caja = padre.getBoundingClientRect();
      const lateral = padre.closest('.filas-lateral')?.getBoundingClientRect();
      if (lateral && (caja.bottom <= lateral.top || caja.top >= lateral.bottom)) {
        alFlotar(false);
        return;
      }
      const { x, y } = posicionMenuLateral(caja, panel.offsetHeight, window.innerHeight);
      panel.style.left = `${x}px`;
      panel.style.top = `${y}px`;
    };
    const afuera = (e: PointerEvent) => {
      if (e.target instanceof Node && !contenedor.contains(e.target)) alFlotar(false);
    };
    const cuadro = porCuadro(ubicar);
    panel.showPopover();
    ubicar();
    window.addEventListener('pointerdown', afuera, true);
    window.addEventListener('scroll', cuadro.pedir, true);
    window.addEventListener('resize', cuadro.pedir);
    return () => {
      if (panel.isConnected) {
        if (panel.contains(document.activeElement)) padre.focus();
        panel.hidePopover();
      }
      window.removeEventListener('pointerdown', afuera, true);
      window.removeEventListener('scroll', cuadro.pedir, true);
      window.removeEventListener('resize', cuadro.pedir);
      cuadro.cancelar();
    };
  });
</script>

{#snippet destinos()}
  {#each grupo.hijos as hijo (hijo.id)}
    {@render filaDestino(hijo, true, evento => {
      elegir(hijo.id, evento);
      if (plegado) alFlotar(false);
    }, teclasHija)}
  {/each}
{/snippet}

<div data-grupo-espacio={grupo.id} bind:this={contenedor} use:interaccionFlotante>
  <button type="button" class="fila-lateral" data-fila data-grupo-activo={grupoActivo ? '' : undefined}
    aria-label={grupo.titulo} aria-controls={id} aria-expanded={expandido} bind:this={padre}
    onkeydown={teclasPadre}
    data-medicion={expandido ? `Cerrar acordeón · ${grupo.titulo}` : `Abrir acordeón · ${grupo.titulo}`}
    onclick={e => alternar(!expandido, e.detail > 0)}>
    <Icono nombre={grupo.icono} tamano={16} trazo={1.5} />
    {#if !plegado}
      <span class="texto-lateral nombre">{grupo.titulo}</span>
      <span data-chevron aria-hidden="true"><Icono nombre="sig" tamano={16} trazo={1.5} /></span>
    {/if}
  </button>
  {#if plegado}
    <div {id} class="menu-lateral" popover="manual" bind:this={menu} role="group" aria-label={grupo.titulo}>
      {@render destinos()}
    </div>
  {:else}
    <div {id} class="recorte-acordeon" inert={!abierto} use:desplegarAcordeon={{ abierto, animar: () => animar }}>
      <div class="caja-acordeon">
        <div class="hijos" role="group" aria-label={grupo.titulo}>
          {@render destinos()}
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .nombre { flex:1; min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  [data-chevron] { display:grid; place-items:center; flex:none; color:var(--txt3); }
  .hijos { margin-inline-start:17.5px; padding-inline-start:1.5px; --inicio-fila-lateral:2px; border-inline-start:1px solid color-mix(in srgb,var(--txt) 8%,transparent); }
  .menu-lateral {
    position:fixed; inset:auto; margin:0; padding:4px; width:228px; max-width:calc(100vw - 58px);
    max-height:calc(100dvh - 16px); overflow:auto; box-sizing:border-box;
    border:1px solid var(--linea); border-radius:8px; background:var(--panel); color:var(--txt); box-shadow:var(--shadow-raised);
  }
</style>
