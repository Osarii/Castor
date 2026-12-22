<script lang="ts">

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
      <h3>¿Cómo seguimos?</h3>
      <p>Pedí algo nuevo, preguntá cómo va o pedile un informe a Quimera.</p>
    </div>
  {:else}
    {#each mensajes as m (m.id)}
      <article class="msg rol-{m.rol}" use:entrarMensaje={m.id}>
        {#if m.rol === 'sistema'}
          <p class="texto"><span>{m.texto}</span> <time datetime={m.creadoEn}>{horaCorta(m.creadoEn)}</time></p>
        {:else}
        <header class="msg-cab">
          <span class="autor" class:solo-lector={m.rol === 'usuario'}>{m.rol === 'usuario' ? 'Vos' : 'Quimera'}</span>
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
              {#if m.accionPendiente.intencion === 'continuar'}
                El proyecto está listo para reanudar. Esto puede iniciar agentes y usar cuota.
              {:else}
                ¿Cancelar la tarea <code>{m.accionPendiente.objetivoId.slice(0, 8)}</code>?
              {/if}
            </p>
            <div class="confirmacion-btns">
              <button
                type="button"
                class={m.accionPendiente.intencion === 'continuar' ? 'control-vista' : 'control-vista peligro'}
                disabled={confirmandoId === m.id}
                onclick={() => void ejecutarConfirmacion(m.id, m.accionPendiente!.objetivoId, m.accionPendiente!.intencion)}
              >
                {#if confirmandoId === m.id}
                  <Icono nombre="girando" clase="gira" />
                  {m.accionPendiente.intencion === 'continuar' ? 'Reanudando…' : 'Cancelando…'}
                {:else}
                  {m.accionPendiente.intencion === 'continuar' ? 'Reanudar proyecto' : 'Confirmar cancelación'}
                {/if}
              </button>
              <button
                type="button"
                class="control-vista fantasma"
                disabled={confirmandoId === m.id}
                onclick={() => onDescartarAccion(m.id)}
              >
                {m.accionPendiente.intencion === 'continuar' ? 'Mantener en pausa' : 'No cancelar'}
              </button>
            </div>
          </div>
        {:else if m.accionPendiente && m.accionPendiente.estado === 'confirmada'}
          <p class="estado-accion">{m.accionPendiente.intencion === 'continuar' ? 'La reanudaste vos.' : 'La tarea se canceló.'}</p>
        {:else if m.accionPendiente && m.accionPendiente.estado === 'descartada'}
          <p class="estado-accion">No se hizo nada. La tarea sigue igual.</p>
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
  <button class="control-vista nuevos" onclick={bajar}>Mensajes nuevos</button>
{/if}
</div>

<style>
  .historial { position:relative; flex:1; min-height:0; display:flex; }
  .nuevos { position:absolute; inset:auto auto 12px 50%; transform:translateX(-50%); background:var(--hoy-suave); white-space:nowrap; }
  .lista-mensajes { flex:1; min-height:0; min-width:0; display:flex; flex-direction:column; gap:20px; overflow-y:auto; padding:22px max(24px, calc((100% - 760px) / 2)); scrollbar-width:thin; }
  .lista-mensajes > :first-child { margin-block-start:auto; }
  .vacio { margin:auto; text-align:center; }
  .vacio h3 { margin:0; color:var(--hoy-titulo); font-size:46px; font-weight:700; line-height:1.05; }
  .vacio p { max-width:34em; margin:10px 0 0; color:var(--txt2); font-size:17px; }
  .msg { align-self:flex-start; min-width:0; max-width:92%; font-size:16px; }
  .msg:has(:global(.tarjeta-plan)) { inline-size:100%; max-width:none; }
  .rol-usuario { display:flex; flex-direction:column-reverse; align-items:flex-end; align-self:flex-end; max-width:76%; }
  .rol-usuario > .texto { padding:11px 17px; border-radius:19px 19px 5px 19px; background:var(--hoy-suave); color:var(--hoy-titulo); }
  .rol-usuario > .msg-cab { margin:4px 4px 0 0; }
  .rol-sistema { align-self:center; max-width:90%; text-align:center; color:var(--txt2); font-size:14px; }
  .rol-sistema time { padding-inline-start:5px; white-space:nowrap; }
  .msg-cab { display:flex; align-items:baseline; gap:10px; margin-bottom:3px; font-size:14px; color:var(--txt2); }
  .autor { font-weight:600; }
  .solo-lector { position:absolute; inline-size:1px; block-size:1px; overflow:hidden; clip-path:inset(50%); }
  time { font-size:13px; font-variant-numeric:tabular-nums; }
  .texto { margin:0; white-space:pre-wrap; overflow-wrap:anywhere; line-height:1.5; }
  .escribiendo { display:inline-flex; align-items:center; gap:8px; color:var(--txt2); font-size:14px; }
  .confirmacion { margin-top:10px; }
  .confirmacion p { margin:0; font-weight:600; }
  .confirmacion-btns { display:flex; flex-wrap:wrap; gap:6px; margin-top:10px; }
  .estado-accion { margin:8px 0 0; color:var(--txt2); font-size:14px; }
</style>
