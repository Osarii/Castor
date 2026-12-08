<script lang="ts">
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irPestana } = usarNavegacion();

  // Lista de mensajes del chat con soporte para tarjetas de plan y confirmación de acciones críticas.
  import { tick } from 'svelte';
  import { aparecer, duraciones } from '$lib/ui/movimiento';
  import Icono from '$lib/ui/Icono.svelte';
  import type { MensajeChat } from '$lib/estado/chats.svelte';
  import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import TarjetaPlan from './TarjetaPlan.svelte';

  let {
    mensajes,
    enviando = false,
    onEnviarPlan,
    onConfirmarAccion,
    onDescartarAccion,
  }: {
    mensajes: MensajeChat[];
    enviando?: boolean;
    onEnviarPlan: (mensajeId: string, planEditado: NuevoObjetivoInput) => Promise<void>;
    onConfirmarAccion: (mensajeId: string, objetivoId: string, intencion: 'cancelar' | 'continuar') => Promise<void>;
    onDescartarAccion: (mensajeId: string) => void;
  } = $props();

  let contenedor: HTMLDivElement | undefined = $state();
  let confirmandoId = $state<string | null>(null);

  let anteriores: Set<string> | undefined;
  const nuevos = new Set<string>();
  let siguiendo = true;
  let hayNuevos = $state(false);

  function actualizarPosicion() {
    if (!contenedor) return;
    siguiendo = contenedor.scrollHeight - contenedor.scrollTop - contenedor.clientHeight < 36;
    if (siguiendo) hayNuevos = false;
  }

  function bajar() {
    if (contenedor) contenedor.scrollTop = contenedor.scrollHeight;
    siguiendo = true;
    hayNuevos = false;
  }

  $effect.pre(() => {
    const ids = mensajes.map(mensaje => mensaje.id);
    const ultimo = ids.at(-1);
    const cambio = ultimo !== undefined && anteriores !== undefined && !anteriores.has(ultimo);
    nuevos.clear();
    if (cambio) nuevos.add(ultimo);
    anteriores = new Set(ids);
    void enviando;
    if (siguiendo) void tick().then(() => { if (siguiendo) bajar(); });
    else if (cambio) hayNuevos = true;
  });

  function entrarMensaje(nodo: HTMLElement, id: string) {
    if (nuevos.delete(id)) return aparecer(nodo, { vars: { y: 8, opacidad: 0 }, dur: duraciones.rapido, curva: 'expo.out' });
  }

  function horaCorta(iso: string): string {
    try {
      return new Date(iso).toLocaleTimeString('es-CR', { hour: '2-digit', minute: '2-digit' });
    } catch {
      return '';
    }
  }

  async function ejecutarConfirmacion(mensajeId: string, objetivoId: string, intencion: 'cancelar' | 'continuar') {
    confirmandoId = mensajeId;
    try {
      await onConfirmarAccion(mensajeId, objetivoId, intencion);
    } finally {
      confirmandoId = null;
    }
  }
</script>

<div class="historial">
<div
  class="lista-mensajes"
  onscroll={actualizarPosicion}
  bind:this={contenedor}
  role="log"
  aria-live="polite"
  aria-relevant="additions text"
  aria-label="Historial de conversación"
>
  {#if mensajes.length === 0}
    <div class="vacio">
      <span class="icono-vacio"><Icono nombre="chat" /></span>
      <h3>Chat de orquestación</h3>
      <p>
        Describe lo que necesitas construir (por ejemplo, «crm para tienda de empanadas») o consulta el estado, pide un informe o controla el objetivo del proyecto.
      </p>
    </div>
  {:else}
    {#each mensajes as m (m.id)}
      <article class="msg rol-{m.rol}" use:entrarMensaje={m.id}>
        {#if m.rol === 'sistema'}
          <p class="texto"><span>{m.texto}</span> <time datetime={m.creadoEn}>{horaCorta(m.creadoEn)}</time></p>
        {:else}
        <header class="msg-cab">
          <span class="autor">{m.rol === 'usuario' ? 'Tú' : 'Agente · Orquestación'}</span>
          <time class="hora" datetime={m.creadoEn}>{horaCorta(m.creadoEn)}</time>
        </header>

        <p class="texto">{m.texto}</p>
        {/if}

        {#if m.plan}
          <TarjetaPlan
            plan={m.plan}
            enviado={Boolean(m.planEnviado)}
            objetivoCreadoId={m.planObjetivoCreadoId ?? null}
            onEnviar={(planEditado) => onEnviarPlan(m.id, planEditado)}
          />
        {/if}

        {#if m.accionPendiente && m.accionPendiente.estado === 'pendiente'}
          <div class="confirmacion" role="region" aria-label="Confirmar acción">
            <p>
              <Icono nombre="alerta" />
              {#if m.accionPendiente.intencion === 'continuar'}
                Continuar puede iniciar agentes reales y consumir cuota. ¿Autorizas el objetivo
                <code>{m.accionPendiente.objetivoId.slice(0, 8)}</code>?
              {:else}
                ¿Deseas cancelar el objetivo <code>{m.accionPendiente.objetivoId.slice(0, 8)}</code>?
              {/if}
            </p>
            <div class="confirmacion-btns">
              <button
                type="button"
                class={m.accionPendiente.intencion === 'continuar' ? 'b primario' : 'b peligro'}
                disabled={confirmandoId === m.id}
                onclick={() => m.accionPendiente!.intencion === 'continuar' ? irPestana('fases') : void ejecutarConfirmacion(m.id, m.accionPendiente!.objetivoId, m.accionPendiente!.intencion)}
              >
                {#if confirmandoId === m.id}
                  <Icono nombre="girando" clase="gira" />
                  {m.accionPendiente.intencion === 'continuar' ? 'Continuando…' : 'Cancelando…'}
                {:else}
                  {m.accionPendiente.intencion === 'continuar' ? 'Revisar en Fases' : 'Confirmar cancelación'}
                {/if}
              </button>
              <button
                type="button"
                class="b"
                disabled={confirmandoId === m.id}
                onclick={() => onDescartarAccion(m.id)}
              >
                {m.accionPendiente.intencion === 'continuar' ? 'Mantener en pausa' : 'No cancelar'}
              </button>
            </div>
          </div>
        {:else if m.accionPendiente && m.accionPendiente.estado === 'confirmada'}
          <p class="estado-accion mono">{m.accionPendiente.intencion === 'continuar' ? 'Continuación autorizada por el operador.' : 'Cancelación confirmada y enviada al orquestador.'}</p>
        {:else if m.accionPendiente && m.accionPendiente.estado === 'descartada'}
          <p class="estado-accion mono">Acción descartada. El objetivo sigue sin cambios.</p>
        {/if}
      </article>
    {/each}
  {/if}

  {#if enviando}
    <div class="msg rol-asistente escribiendo" role="status">
      <Icono nombre="girando" clase="gira" />
      <span>Consultando a Quimera…</span>
    </div>
  {/if}
</div>
{#if hayNuevos}
  <button class="control-vista nuevos" onclick={bajar}>Mensajes nuevos ↓</button>
{/if}
</div>

<style>
  .historial { position:relative; flex:1; min-height:0; display:flex; }
  .nuevos { position:absolute; inset:auto auto 8px 50%; transform:translateX(-50%); background:var(--lateral-vista); border:1px solid var(--linea2); border-radius:var(--r-boton); white-space:nowrap; }
  .lista-mensajes {
    flex: 1;
    min-height: 0;
    min-width: 0;
    scrollbar-gutter: stable;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 4px 2px 12px;
  }
  .vacio {
    margin: auto;
    max-width: 440px;
    text-align: center;
    padding: 28px 16px;
    color: var(--txt2);
  }
  .icono-vacio {
    width: 40px;
    height: 40px;
    margin: 0 auto 10px;
    border-radius: 12px;
    background: var(--panel);
    color: var(--pri-t);
    display: grid;
    place-items: center;
  }
  .vacio h3 {
    margin: 0 0 6px;
    font-size: 1rem;
    color: var(--txt);
  }
  .vacio p {
    margin: 0;
    font-size: 0.8125rem;
    line-height: 1.5;
  }
  .msg { max-width:min(100%,72ch); align-self:flex-start; min-width:0; }
  .msg.rol-usuario { max-width:85%; align-self:flex-end; padding:8px 12px; border-radius:var(--r-md); background:var(--hover-vista); }
  .msg.rol-sistema { align-self:center; max-width:90%; text-align:center; color:var(--txt2); font-size:var(--f-etiqueta); }
  .rol-sistema .texto { display:inline-block; padding:3px 9px; border-radius:var(--r-md); background:var(--lateral-vista); }
  .rol-sistema time { padding-inline-start:5px; white-space:nowrap; }
  .msg-cab { display:flex; align-items:baseline; gap:8px; margin-bottom:2px; font-size:var(--f-etiqueta); color:var(--txt2); }
  .autor { font-weight:550; }
  time { font-variant-numeric:tabular-nums; }
  .texto {
    margin: 0;
    white-space: pre-wrap;
    word-break: break-word;
    line-height: 1.5;
  }
  .escribiendo {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--txt2);
    font-size: 0.8125rem;
  }
  .confirmacion {
    margin-top: 10px;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--rojof);
    border: 1px solid color-mix(in srgb, var(--rojo) 35%, transparent);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .confirmacion p {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.78125rem;
  }
  .confirmacion-btns {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .estado-accion {
    margin: 8px 0 0;
    color: var(--txt3);
  }
</style>
