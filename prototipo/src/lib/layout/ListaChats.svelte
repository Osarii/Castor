<script lang="ts">
  // Bloque «Chats» en la barra lateral de Castor: un chat por proyecto.
  import {
    abrirChat,
    chats,
    nav,
    proyectos,
    seleccionarChatProyecto,
    ultimoMensajeDe,
    obtenerErrorServidorBarra,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  let mostrarSelector = $state(false);

  const errorActivo = $derived(obtenerErrorServidorBarra());

  const conConversacion = $derived(
    proyectos.lista.filter((p) => Boolean(chats.porProyecto[p.id])),
  );

  const sinConversacion = $derived(
    proyectos.lista.filter((p) => !chats.porProyecto[p.id]),
  );

  function abrirProyectoEnChat(proyectoId: string) {
    seleccionarChatProyecto(proyectoId);
    abrirChat();
    mostrarSelector = false;
  }

  function resumenChat(proyectoId: string, respaldo: string): string {
    const ultimo = ultimoMensajeDe(proyectoId);
    if (ultimo) return ultimo.texto;
    return respaldo || 'Sin mensajes todavía';
  }
</script>

<section class="bloque-chats" aria-label="Chats por proyecto">
  <div class="sec">
    <span>CHATS</span>
    <button
      type="button"
      aria-label="Abrir chat de un proyecto"
      aria-expanded={mostrarSelector}
      title="Abrir chat de un proyecto"
      onclick={() => { mostrarSelector = !mostrarSelector; }}
    >
      <Icono nombre="mas" />
    </button>
  </div>

  {#if mostrarSelector}
    <div class="selector-nuevo" role="region" aria-label="Elegir proyecto para chatear">
      {#if errorActivo}
        <p class="nota-selector error">No disponible mientras el servidor no responda.</p>
      {:else if sinConversacion.length > 0}
        {#each sinConversacion as p (p.id)}
          <button type="button" class="opcion-nuevo" onclick={() => abrirProyectoEnChat(p.id)}>
            <span class="mini" style:background={p.color}>{p.iniciales}</span>
            <span class="nombre">{p.nombre}</span>
          </button>
        {/each}
      {:else if proyectos.lista.length > 0}
        <p class="nota-selector">Todos los proyectos ya tienen un chat abierto.</p>
      {:else}
        <p class="nota-selector">No hay proyectos disponibles.</p>
      {/if}
    </div>
  {/if}

  {#if errorActivo}
    <div class="chats-vacio">
      <p class="nota-vacio error">Chats no disponibles sin conexión con el servidor.</p>
    </div>
  {:else if conConversacion.length === 0}
    <div class="chats-vacio">
      {#if proyectos.lista.length > 0}
        {#each proyectos.lista as p (p.id)}
          <button
            type="button"
            class="btn-abrir-primero"
            onclick={() => abrirProyectoEnChat(p.id)}
          >
            <Icono nombre="chat" />
            <span>Abrir chat de {p.nombre}</span>
          </button>
        {/each}
      {:else}
        <p class="nota-vacio">Sin conversaciones activas.</p>
      {/if}
    </div>
  {:else}
    <ul class="lista-chats">
      {#each conConversacion as p (p.id)}
        {@const activo = nav.pantalla === 'chat' && chats.activoProyectoId === p.id}
        {@const fase = p.tareas[0]?.texto ?? p.estadoTexto}
        <li>
          <button
            type="button"
            class="item-chat"
            class:activo
            aria-current={activo ? 'page' : undefined}
            onclick={() => abrirProyectoEnChat(p.id)}
          >
            <span class="mini" style:background={p.color}>{p.iniciales}</span>
            <span class="detalle">
              <span class="nombre">{p.nombre}</span>
              <small class="extracto">{resumenChat(p.id, fase)}</small>
            </span>
          </button>
        </li>
      {/each}
    </ul>
    {#if sinConversacion.length > 0}
      <div class="chats-pendientes">
        {#each sinConversacion as p (p.id)}
          <button
            type="button"
            class="btn-abrir-pendiente"
            onclick={() => abrirProyectoEnChat(p.id)}
          >
            <Icono nombre="mas" />
            <span>Abrir chat de {p.nombre}</span>
          </button>
        {/each}
      </div>
    {/if}
  {/if}
</section>

<style>
  .bloque-chats {
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .sec {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 8px 4px;
    font: 500 11px var(--mono);
    letter-spacing: 0.06em;
    color: var(--tx-3);
  }
  .sec button {
    width: 22px;
    height: 22px;
    display: grid;
    place-items: center;
    border-radius: 6px;
    color: var(--tx-3);
  }
  .sec button:hover {
    background: var(--hover);
    color: var(--tx);
  }
  .sec :global(.ic) {
    width: 15px;
    height: 15px;
  }
  .selector-nuevo {
    padding: 6px;
    border-radius: 11px;
    background: var(--bloque-2);
    box-shadow: inset 0 0 0 1px var(--line);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .opcion-nuevo {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border-radius: 8px;
    text-align: left;
    font-size: 12.5px;
  }
  .opcion-nuevo:hover {
    background: var(--hover);
  }
  .nota-selector,
  .nota-vacio {
    margin: 0;
    padding: 4px 6px;
    font-size: 12px;
    color: var(--tx-3);
  }
  .nota-selector.error,
  .nota-vacio.error {
    color: #d9776f;
  }
  .chats-vacio {
    padding: 0 4px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .btn-abrir-primero {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    background: var(--bloque-2);
    color: var(--tx-2);
    font-size: 12.5px;
    text-align: left;
    transition: background-color 0.2s, color 0.2s;
  }
  .btn-abrir-primero:hover {
    background: var(--line-2);
    color: var(--tx);
  }
  .btn-abrir-primero :global(.ic) {
    width: 15px;
    height: 15px;
  }
  .chats-pendientes {
    display: flex;
    flex-direction: column;
    gap: 3px;
    margin-top: 4px;
    padding: 4px 2px 0;
    border-top: 1px dashed var(--line);
  }
  .btn-abrir-pendiente {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 6px 8px;
    border-radius: 8px;
    background: transparent;
    color: var(--tx-2);
    font-size: 12px;
    text-align: left;
    transition: background-color 0.2s, color 0.2s;
  }
  .btn-abrir-pendiente:hover {
    background: var(--hover);
    color: var(--tx);
  }
  .btn-abrir-pendiente :global(.ic) {
    width: 13px;
    height: 13px;
    color: var(--lima);
  }
  .lista-chats {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .item-chat {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 7px 8px;
    border-radius: 11px;
    text-align: left;
    transition: background-color 0.2s;
  }
  .item-chat:hover {
    background: var(--hover);
  }
  .item-chat.activo {
    background: var(--bloque-2);
    box-shadow: inset 0 0 0 1px var(--line-2);
  }
  .mini {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    display: grid;
    place-items: center;
    font: 700 11px var(--sans);
    color: #0b2414;
    flex: none;
  }
  .detalle {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }
  .nombre {
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .extracto {
    font-size: 11.5px;
    color: var(--tx-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
