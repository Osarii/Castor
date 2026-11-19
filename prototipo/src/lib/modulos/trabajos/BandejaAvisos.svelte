<script lang="ts">
  import {
    abrirTrabajo,
    atenderAviso,
    avisos,
    avisosPendientes,
    dispositivos,
    simularAvisoNuevo,
    solicitarPermisoNotificaciones,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  const pendientes = $derived(avisosPendientes());
  const resueltos = $derived(avisos.lista.filter((a) => a.resuelto));
  let procesandoId = $state<string | null>(null);

  async function responder(avisoId: string, accionId: string) {
    if (!dispositivos.escritorioConectado || procesandoId) return;
    procesandoId = avisoId;
    const res = await atenderAviso(avisoId, accionId);
    procesandoId = null;
    if (res && accionId === 'ver') {
      abrirTrabajo(res.trabajoId);
    }
  }
</script>

<div class="bandeja">
  <section class="trab-hoja">
    <div class="cab-av">
      <div>
        <span class="mono">Bandeja del consultor</span>
        <h2 class="trab-h2">Necesitan tu decisión</h2>
      </div>
      <span class="badge-total mono">{pendientes.length} pendientes</span>
    </div>
    <p class="trab-guia">
      Castor te avisa solo cuando hace falta una persona: al agotar 3 reparaciones automáticas, cuando un cliente aprueba o cuando falta una respuesta.
    </p>

    <div class="herramientas-av">
      <button type="button" class="trab-sec" onclick={simularAvisoNuevo}>
        <Icono nombre="campana" />Simular aviso nuevo
      </button>

      {#if avisos.permisoSistema === 'default'}
        <button type="button" class="trab-sec" onclick={solicitarPermisoNotificaciones}>
          Activar avisos del navegador
        </button>
      {:else if avisos.permisoSistema === 'granted'}
        <span class="permiso-ok mono">Avisos del navegador activos</span>
      {:else}
        <span class="permiso-nota">Aviso emergente del sistema no disponible aquí; verás el banner dentro de la app.</span>
      {/if}
    </div>

    {#if !dispositivos.escritorioConectado}
      <p class="aviso-off" role="status">
        Escritorio desconectado: puedes leer tus avisos, pero reconecta para enviar decisiones.
      </p>
    {/if}

    {#if pendientes.length === 0}
      <div class="todo-listo">
        <Icono nombre="hecho" />
        <p>Todo al día. No hay decisiones pendientes en este momento.</p>
      </div>
    {:else}
      <div class="lista-av">
        {#each pendientes as av (av.id)}
          <article class="tarjeta-av" class:reparaciones={av.tipo === 'reparaciones'}>
            <div class="av-meta">
              <span class="mono">{av.cliente}</span>
              <span class="mono">{av.cuando}</span>
            </div>

            <h3>{av.titulo}</h3>
            <p class="av-det">{av.detalle}</p>

            {#if av.tipo === 'reparaciones'}
              <div class="reparaciones-bar" aria-label="3 de 3 reparaciones agotadas">
                <span class="rep-punto"></span>
                <span class="rep-punto"></span>
                <span class="rep-punto"></span>
                <span class="mono">3 de 3 intentos agotados · trabajo pausado</span>
              </div>
            {/if}

            <div class="av-acciones">
              {#each av.acciones.slice(0, 2) as ac (ac.id)}
                <button
                  type="button"
                  class={ac.primaria ? 'trab-cta btn-av' : 'trab-sec btn-av'}
                  disabled={!dispositivos.escritorioConectado || procesandoId === av.id}
                  onclick={() => responder(av.id, ac.id)}
                >
                  {ac.etiqueta}
                </button>
              {/each}
            </div>
          </article>
        {/each}
      </div>
    {/if}
  </section>

  {#if resueltos.length > 0}
    <section class="trab-hoja" aria-label="Decisiones recientes">
      <span class="mono">Resueltos recientemente</span>
      <ul class="resueltos">
        {#each resueltos as r (r.id)}
          <li>
            <strong>{r.titulo}</strong>
            <small>{r.cliente} · {r.resolucion}</small>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
</div>

<style>
  .bandeja { display: grid; gap: 12px; }
  .cab-av {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 10px;
    flex-wrap: wrap;
  }
  .badge-total {
    padding: 5px 10px;
    border-radius: 99px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-weight: 600;
  }
  .herramientas-av {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-bottom: 14px;
  }
  .permiso-ok {
    padding: 6px 10px;
    border-radius: 99px;
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
  }
  .permiso-nota { font-size: 12px; color: var(--tx-3); }
  .aviso-off {
    margin: 0 0 12px;
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-size: 13px;
  }
  .todo-listo {
    padding: 24px 14px;
    border-radius: 16px;
    background: var(--bloque-2);
    text-align: center;
    color: var(--tx-2);
    display: grid;
    justify-items: center;
    gap: 8px;
  }
  .todo-listo :global(.ic) { width: 28px; height: 28px; color: var(--ac); }
  .todo-listo p { margin: 0; }

  .lista-av { display: grid; gap: 12px; }
  .tarjeta-av {
    padding: 16px;
    border-radius: 16px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    display: grid;
    gap: 8px;
  }
  .tarjeta-av.reparaciones { border-color: var(--ambar); }
  .av-meta {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    color: var(--tx-3);
  }
  .tarjeta-av h3 { margin: 0; font-size: 15.5px; font-weight: 700; line-height: 1.3; }
  .av-det { margin: 0; font-size: 13.5px; color: var(--tx-2); line-height: 1.45; }
  .reparaciones-bar {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--ambar);
    font-weight: 600;
  }
  .rep-punto {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--ambar);
  }
  .av-acciones {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-top: 4px;
  }
  .btn-av { width: 100%; }

  .resueltos { list-style: none; padding: 0; margin: 10px 0 0; display: grid; gap: 8px; }
  .resueltos li {
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--bloque-2);
    display: grid;
    gap: 2px;
  }
  .resueltos strong { font-size: 13.5px; }
  .resueltos small { font-size: 12px; color: var(--tx-3); }

  @media (max-width: 400px) {
    .av-acciones { grid-template-columns: 1fr; }
  }
</style>
