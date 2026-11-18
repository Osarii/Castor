<script lang="ts">
  import { onMount } from 'svelte';
  import type { ContextoBlanco, OpcionMenu } from './menu';
  import { calcularPosicionMenu } from './menu';
  import Icono from '$lib/ui/Icono.svelte';

  let {
    x,
    y,
    blanco,
    opciones,
    oncerrar,
  }: {
    x: number;
    y: number;
    blanco: ContextoBlanco;
    opciones: OpcionMenu[];
    oncerrar: () => void;
  } = $props();

  let menuEl: HTMLDivElement | undefined = $state();
  let botonesEl: HTMLButtonElement[] = [];
  let indice = $state(0);
  let posAjustada = $state<{ x: number; y: number } | null>(null);
  const pos = $derived(posAjustada ?? { x, y });

  function reposicionar() {
    if (!menuEl) {
      posAjustada = null;
      return;
    }
    const rect = menuEl.getBoundingClientRect();
    posAjustada = calcularPosicionMenu(
      { x, y },
      { ancho: rect.width || 240, alto: rect.height || 160 },
      { ancho: window.innerWidth, alto: window.innerHeight }
    );
  }

  $effect(() => {
    void x; void y;
    reposicionar();
  });

  onMount(() => {
    reposicionar();
    const primeraHabilitada = opciones.findIndex((o) => !o.deshabilitado);
    indice = primeraHabilitada >= 0 ? primeraHabilitada : 0;
    requestAnimationFrame(() => {
      botonesEl[indice]?.focus();
    });
  });

  function alPulsarTecla(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      oncerrar();
      return;
    }
    if (e.key === 'Tab') {
      oncerrar();
      return;
    }

    if (e.key === 'ArrowDown') {
      e.preventDefault();
      let sig = (indice + 1) % opciones.length;
      let cont = 0;
      while (opciones[sig]?.deshabilitado && cont < opciones.length) {
        sig = (sig + 1) % opciones.length;
        cont++;
      }
      indice = sig;
      botonesEl[indice]?.focus();
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      let ant = (indice - 1 + opciones.length) % opciones.length;
      let cont = 0;
      while (opciones[ant]?.deshabilitado && cont < opciones.length) {
        ant = (ant - 1 + opciones.length) % opciones.length;
        cont++;
      }
      indice = ant;
      botonesEl[indice]?.focus();
    } else if (e.key === 'Home') {
      e.preventDefault();
      const primero = opciones.findIndex((o) => !o.deshabilitado);
      if (primero >= 0) {
        indice = primero;
        botonesEl[indice]?.focus();
      }
    } else if (e.key === 'End') {
      e.preventDefault();
      for (let i = opciones.length - 1; i >= 0; i--) {
        if (!opciones[i]?.deshabilitado) {
          indice = i;
          botonesEl[indice]?.focus();
          break;
        }
      }
    }
  }

  function alPulsarVentana(e: PointerEvent) {
    if (menuEl && !menuEl.contains(e.target as Node)) {
      oncerrar();
    }
  }

  async function ejecutarOpcion(op: OpcionMenu) {
    if (op.deshabilitado) return;
    oncerrar();
    await op.ejecutar();
  }
</script>

<svelte:window
  onpointerdown={alPulsarVentana}
  onkeydown={alPulsarTecla}
  onresize={oncerrar}
  onblur={oncerrar}
/>

<div
  bind:this={menuEl}
  class="menu-contexto isla"
  role="menu"
  aria-label="Menú contextual del lienzo"
  tabindex="-1"
  style:left="{pos.x}px"
  style:top="{pos.y}px"
  oncontextmenu={(e) => {
    e.preventDefault();
    e.stopPropagation();
  }}
>
  {#if blanco.tipo === 'proyecto'}
    <div class="cab-proy" role="none">
      <span class="mini-ini" style:background={blanco.proyecto.color}>{blanco.proyecto.iniciales}</span>
      <div class="cab-info">
        <span class="nombre">{blanco.proyecto.nombre}</span>
        <span class="sub mono">{blanco.proyecto.estadoTexto}</span>
      </div>
    </div>
    <div class="sep" role="separator"></div>
  {:else if blanco.tipo === 'etapa'}
    <div class="cab-etapa" role="none">
      <span class="tag-etapa mono">{blanco.etapa.tipo}</span>
      <span class="nombre-etapa">{blanco.etapa.titulo}</span>
    </div>
    <div class="sep" role="separator"></div>
  {:else}
    <div class="cab-lienzo mono" role="none">
      <span>LIENZO</span>
    </div>
    <div class="sep" role="separator"></div>
  {/if}

  <div class="lista-opciones" role="none">
    {#each opciones as op, i (op.id)}
      <button
        bind:this={botonesEl[i]}
        type="button"
        role="menuitem"
        class="opcion"
        class:activa={indice === i}
        disabled={op.deshabilitado}
        tabindex={indice === i ? 0 : -1}
        onclick={() => ejecutarOpcion(op)}
        onpointerenter={() => { if (!op.deshabilitado) indice = i; }}
      >
        {#if op.icono}
          <span class="ico"><Icono nombre={op.icono} /></span>
        {/if}
        <span class="etiqueta">{op.etiqueta}</span>
        {#if op.nota}
          <span class="nota mono">{op.nota}</span>
        {/if}
        {#if op.atajo}
          <kbd class="atajo mono">{op.atajo}</kbd>
        {/if}
      </button>

      {#if op.separadorDespues && i < opciones.length - 1}
        <div class="sep" role="separator"></div>
      {/if}
    {/each}
  </div>
</div>

<style>
  .menu-contexto {
    position: fixed;
    z-index: 50;
    width: 240px;
    padding: 6px;
    border-radius: var(--r-md);
    background: var(--isla);
    box-shadow: var(--sombra), 0 0 0 1px var(--line);
    animation: menu-entra 0.16s var(--e-res);
    transform-origin: top left;
    user-select: none;
  }
  @keyframes menu-entra {
    from {
      opacity: 0;
      transform: scale(0.95);
    }
  }

  .cab-proy {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 8px 8px;
  }
  .mini-ini {
    width: 26px;
    height: 26px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    font: 700 12px var(--sans);
    color: #0b2414;
    flex: none;
  }
  .cab-info {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.2;
  }
  .cab-info .nombre {
    font-weight: 600;
    font-size: 13px;
    color: var(--tx);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .cab-info .sub {
    font-size: 10.5px;
    color: var(--tx-3);
  }

  .cab-etapa {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 5px 8px 7px;
  }
  .tag-etapa {
    font-size: 10px;
    color: var(--ac);
    letter-spacing: 0.05em;
  }
  .nombre-etapa {
    font-weight: 600;
    font-size: 12.5px;
    color: var(--tx);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .cab-lienzo {
    padding: 4px 8px 6px;
    font-size: 10.5px;
    letter-spacing: 0.06em;
    color: var(--tx-3);
    font-weight: 600;
  }

  .sep {
    height: 1px;
    background: var(--line);
    margin: 4px 4px 5px;
  }

  .lista-opciones {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .opcion {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    height: 32px;
    padding: 0 9px;
    border-radius: 9px;
    font-size: 13px;
    font-weight: 500;
    color: var(--tx);
    text-align: left;
    transition: background-color 0.14s, color 0.14s;
  }
  .opcion:hover:not(:disabled),
  .opcion.activa:not(:disabled) {
    background: var(--hover);
    color: var(--tx);
  }
  .opcion:focus-visible {
    outline: 2px solid var(--lima);
    outline-offset: -1px;
  }
  .opcion:disabled {
    opacity: 0.42;
    cursor: not-allowed;
    color: var(--tx-3);
  }

  .ico {
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    color: var(--tx-2);
    flex: none;
  }
  .opcion:hover:not(:disabled) .ico,
  .opcion.activa:not(:disabled) .ico {
    color: var(--ac);
  }

  .etiqueta {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nota {
    font-size: 11px;
    color: var(--tx-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 105px;
    text-align: right;
  }

  .atajo {
    font-size: 10px;
    color: var(--tx-3);
    background: var(--bloque-2);
    border: 1px solid var(--line);
    border-radius: 4px;
    padding: 1px 5px;
    margin-left: auto;
  }
</style>
