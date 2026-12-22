<script lang="ts">
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import CampoSugerencia from '$lib/ui/CampoSugerencia.svelte';
  import { OPCIONES_TIPO_APP, type TipoApp } from './nuevaAppModelo';

  let {
    titulo = $bindable(''),
    criterio = $bindable(''),
    tipo = $bindable<TipoApp>('auto'),
    sugerenciaPedido,
    sugerenciaPedidoVisible = $bindable(false),
    rutaVisible,
    deshabilitado = false,
    bloquearNombre = false,
    bloquearCarpeta = false,
    alCambiarCarpeta,
  }: {
    titulo: string;
    criterio: string;
    tipo: TipoApp;
    sugerenciaPedido?: string;
    sugerenciaPedidoVisible?: boolean;
    rutaVisible: string;
    deshabilitado?: boolean;
    bloquearNombre?: boolean;
    bloquearCarpeta?: boolean;
    alCambiarCarpeta: () => void;
  } = $props();

  let grupoTipos = $state<HTMLElement>();

  function elegirTipo(id: TipoApp) {
    if (deshabilitado) return;
    tipo = id;
  }

  function teclasTipo(evento: KeyboardEvent, indice: number) {
    if (deshabilitado) return;
    let siguiente = -1;
    if (evento.key === 'ArrowRight' || evento.key === 'ArrowDown') {
      siguiente = (indice + 1) % OPCIONES_TIPO_APP.length;
    } else if (evento.key === 'ArrowLeft' || evento.key === 'ArrowUp') {
      siguiente = (indice - 1 + OPCIONES_TIPO_APP.length) % OPCIONES_TIPO_APP.length;
    } else if (evento.key === 'Home') {
      siguiente = 0;
    } else if (evento.key === 'End') {
      siguiente = OPCIONES_TIPO_APP.length - 1;
    }
    if (siguiente < 0) return;
    evento.preventDefault();
    const opcion = OPCIONES_TIPO_APP[siguiente];
    tipo = opcion.id;
    grupoTipos?.querySelectorAll<HTMLButtonElement>('[role="radio"]')[siguiente]?.focus();
  }
</script>

<label class="campo-app">Nombre de la app
  <input
    name="titulo"
    bind:value={titulo}
    maxlength="200"
    required
    autocomplete="off"
    placeholder="Nombre"
    disabled={deshabilitado || bloquearNombre}
  />
</label>

<label class="campo-app">¿Qué debe hacer la app?
  <CampoSugerencia
    id="nuevo-proyecto-pedido"
    bind:value={criterio}
    sugerencia={sugerenciaPedido}
    required
    disabled={deshabilitado}
    maxAlto="220px"
    aria-describedby={sugerenciaPedidoVisible ? 'nuevo-proyecto-pedido-pista' : undefined}
    alCambiarVisible={(visible) => (sugerenciaPedidoVisible = visible)}
  />
  {#if sugerenciaPedidoVisible}
    <small id="nuevo-proyecto-pedido-pista" class="pista-app">Tab acepta · Esc descarta</small>
  {/if}
</label>

<div class="grupo-tipo">
  <span id="nueva-app-tipo-etiqueta" class="etiqueta-grupo">Tipo de app</span>
  <div
    class="opciones-tipo"
    role="radiogroup"
    aria-labelledby="nueva-app-tipo-etiqueta"
    bind:this={grupoTipos}
  >
    {#each OPCIONES_TIPO_APP as opcion, indice (opcion.id)}
      {@const activo = tipo === opcion.id}
      <button
        type="button"
        role="radio"
        class="opcion-tipo"
        class:activo
        aria-checked={activo}
        tabindex={activo ? 0 : -1}
        disabled={deshabilitado}
        onclick={() => elegirTipo(opcion.id)}
        onkeydown={(evento) => teclasTipo(evento, indice)}
      >{opcion.etiqueta}</button>
    {/each}
  </div>
</div>

<p class="destino-app">
  <span>Se guardará en <code>{rutaVisible}</code></span>
  <BotonPagina variante="discreto" tamano="fila"
    onclick={alCambiarCarpeta}
    disabled={deshabilitado || bloquearCarpeta}
  >Cambiar</BotonPagina>
</p>

<style>
  :global(.dialogo[role='dialog']):has(.campo-app) {
    background:var(--hoy-fondo);
    border:0;
    box-shadow:none;
  }
  :global(.dialogo[role='dialog']):has(.campo-app) > :global(:is(.cabecera,.pie)) {
    background:var(--hoy-fondo);
    border:0;
  }
  :global(.dialogo[role='dialog']):has(.campo-app) :global(#nueva-tarea-titulo) {
    color:var(--hoy-titulo);
    font:700 28px/1.1 var(--titulo);
  }
  .campo-app {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    font-size: var(--f-base);
    font-weight: 600;
    min-width: 0;
  }
  input {
    width: 100%;
    min-width: 0;
    max-width: 100%;
    box-sizing: border-box;
    min-height:42px;
    padding: 8px 12px;
    background: var(--hoy-suave);
    border: 0;
    border-radius: var(--r-control);
    color: var(--txt);
    font: inherit;
  }
  .pista-app {
    margin: 0;
    font-size: var(--f-sec);
    font-weight: 400;
    color: var(--txt3);
    line-height: 1.45;
  }
  .grupo-tipo {
    display: grid;
    gap: 6px;
    min-width: 0;
  }
  .etiqueta-grupo {
    font-size: var(--f-base);
    font-weight: 600;
    color: var(--txt);
  }
  .opciones-tipo {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-width: 0;
  }
  .opcion-tipo {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 34px;
    padding: 6px 12px;
    border: 0;
    border-radius: 17px;
    background: transparent;
    color: var(--txt2);
    font-size: var(--f-base);
    font-weight: 500;
    cursor: default;

  }
  .opcion-tipo:hover:not(:disabled) {
    background: var(--hoy-suave-hover);
    color: var(--txt);
  }
  .opcion-tipo.activo {
    background: var(--hoy-lleno);
    color: var(--hoy-sobre-lleno);
    font-weight: 600;
  }
  .opcion-tipo:disabled {
    opacity: .5;
  }
  .destino-app {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px;
    margin: 0;
    font-size: var(--f-sec);
    color: var(--txt3);
    line-height: 1.45;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .destino-app code {
    font-family: var(--mono);
    font-size: var(--f-sec);
    color: var(--txt2);
  }
  input:focus-visible,
  .opcion-tipo:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }

  .campo-app :global(.campo-sugerencia) {
    background:var(--hoy-suave);
    border:0;
  }

  .campo-app :global(.campo-sugerencia:has(textarea:focus-visible)) {
    outline:2px solid var(--hoy-titulo);
    outline-offset:2px;
  }
</style>
