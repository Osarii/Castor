<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Panda from '$lib/modulos/asistente/Panda.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Portal from '$lib/ui/Portal.svelte';
  import { panda } from '$lib/modulos/asistente/preferencias.svelte';
  import { mostrarResplandor, reaccionAnterior, type Hecho } from '$lib/modulos/asistente/orbe';
  import type { Estado } from '$lib/modulos/asistente/modelo';
  import { tareasVisibles, irTarea, abrirPestanaTarea } from '$lib/estado';

  let { soloEscucha = false }: { soloEscucha?: boolean } = $props();
  let abierto = $state(false), foco = $state(false), visible = $state(false);
  let estado = $state<Estado>('reposo'), texto = $state('Disponible');
  let borrador = $state('');
  let aviso = $state<Hecho | null>(null), boton = $state<HTMLButtonElement>();
  let ultimoAviso = 0;
  const anteriores = new Map<string, string>();
  function cerrar() { abierto = false; estado = 'reposo'; texto = 'Disponible'; queueMicrotask(() => boton?.focus()); }
  function alternar() { if (abierto) cerrar(); else { aviso = null; abierto = true; } }
  function teclado(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.altKey && !e.shiftKey && e.code === 'KeyP' && !e.repeat && !document.querySelector('[aria-modal="true"]')) {
      e.preventDefault(); alternar();
    }
  }
  function irAviso() {
    const tarea = tareasVisibles().find(t => t.proyecto.id === aviso?.proyecto && (t.id === aviso?.id || t.objetivo.tareas.some(f => `${t.id}:${f.id}` === aviso?.id)));
    aviso = null;
    if (tarea) { abrirPestanaTarea(tarea.id); irTarea(tarea.proyecto.id, tarea.id, 'fases'); }
  }
  $effect(() => {
    if (!visible || !foco || panda.oculto || !panda.reacciones) { aviso = null; return; }
    const hechos = tareasVisibles().flatMap(t => [
      { id: t.id, proyecto: t.proyecto.id, titulo: t.titulo, estado: t.estado },
      ...t.objetivo.tareas.map((f, i) => ({ id: `${t.id}:${f.id}`, proyecto: t.proyecto.id, titulo: `Fase ${i + 1} · ${t.titulo}`, estado: f.estado })),
    ]);
    const h = reaccionAnterior(anteriores, hechos);
    if (h && !untrack(() => abierto || !!aviso) && Date.now() - ultimoAviso > 90000 &&
      !document.querySelector('[aria-modal="true"], dialog[open], [role="menu"]') &&
      !document.activeElement?.closest('input,textarea,select,[contenteditable],[role="textbox"]')) {
      ultimoAviso = Date.now(); aviso = h;
    }
    if (aviso && !hechos.some(h => h.id === aviso?.id && h.estado === aviso.estado)) aviso = null;
  });
  onMount(() => {
    const actualizar = () => { foco = document.hasFocus(); visible = !document.hidden; };
    actualizar();
    window.addEventListener('focus', actualizar); window.addEventListener('blur', actualizar);
    document.addEventListener('visibilitychange', actualizar);
    window.addEventListener('quimera:asistente', alternar);
    return () => {
      window.removeEventListener('focus', actualizar); window.removeEventListener('blur', actualizar);
      document.removeEventListener('visibilitychange', actualizar);
      window.removeEventListener('quimera:asistente', alternar);
    };
  });
</script>

<svelte:window onkeydown={teclado} />
<Portal><div class="resplandor" class:encendido={mostrarResplandor(abierto, foco, visible, estado)} aria-hidden="true"></div></Portal>
<div data-panda data-estado={estado} class="entrada-asistente" class:solo-escucha={soloEscucha} aria-hidden={soloEscucha}>
  {#if !soloEscucha}
  <button bind:this={boton} data-panda-acceso class="acceso" class:oculto={panda.oculto} type="button" aria-label={`Abrir asistente · ${texto}`} aria-expanded={abierto} aria-keyshortcuts="Control+Alt+P Meta+Alt+P" title={`${texto} · Ctrl/⌘ + Alt + P`} onclick={alternar}>
    <span class="orbe"><Panda {estado} /></span>
  </button>
  <div class="panel-entrada">
  <div class="identidad"><strong>Tu panda Quimera</strong><span class="estado" role="status">{texto}</span></div>
  <form class="entrada" onsubmit={(e) => { e.preventDefault(); aviso = null; abierto = true; }}>
    <input aria-label="Mensaje para el asistente" placeholder="¿Qué quieres resolver?" bind:value={borrador} maxlength="3000" disabled={abierto} />
    <button type="submit" aria-label="Preparar mensaje en el asistente" disabled={abierto || !borrador.trim()} title="Revisar antes de enviar"><Icono nombre="enviar" /></button>
  </form>
  </div>
  {/if}
  {#if abierto}
    <Portal><div class="globo">
      {#await import('$lib/modulos/asistente/Asistente.svelte')}<p role="status">Abriendo asistente…</p><button onclick={cerrar}>Cerrar</button>{:then modulo}<modulo.default {cerrar} mensajeInicial={borrador} alEstado={(nuevo, etiqueta) => { estado = nuevo; texto = etiqueta; }} />{:catch}<p role="alert">No se pudo abrir el asistente. Cierra y vuelve a abrir.</p><button onclick={cerrar}>Cerrar</button>{/await}
    </div></Portal>
  {:else if aviso && visible && foco && !panda.oculto}
    <Portal><div class="globo reaccion">
      <p role="status">{aviso.estado === 'necesita' ? 'Esta tarea te necesita' : aviso.estado === 'fallida' ? 'Una fase falló' : 'Una fase terminó'}: {aviso.titulo}</p>
      <button onclick={irAviso}>Ir a Fases</button><button aria-label="Descartar reacción del panda" onclick={() => aviso = null}>Descartar</button>
    </div></Portal>
  {/if}
</div>

<style>
  .resplandor{position:fixed;inset:0;z-index:90;pointer-events:none!important;border-radius:12px;box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--pri) 18%,transparent),inset 0 0 22px 3px color-mix(in srgb,var(--pri) 12%,transparent);opacity:0;transition:opacity 160ms ease-out}
  .resplandor.encendido{opacity:1}
  @media(prefers-reduced-motion:reduce){.resplandor{transition:none}}
  :global([data-estimulacion='reducida']) .resplandor{transition:none}
  .entrada-asistente{display:flex;align-items:center;gap:10px;min-width:0;color:var(--txt);padding:10px;border:1px solid var(--linea2);border-radius:var(--r-capsula);background:var(--glass-reflejo,none),var(--barra-cristal);box-shadow:var(--sombra-ventana)}
  .solo-escucha{display:none!important}
  .acceso{display:flex;flex:none;align-items:center;min-height:48px;border-radius:var(--r-control);color:var(--txt);text-align:left}
  .acceso:hover{background:var(--hover)}.orbe{display:block;width:4.5rem;height:4.5rem;flex:none;padding:4px;border:1px solid var(--linea2);border-radius:16px;background:var(--campo)}
  .panel-entrada{display:grid;flex:1;gap:8px;min-width:0}.identidad{display:flex;flex-wrap:wrap;align-items:baseline;gap:4px 8px;min-width:0}.identidad strong{font-size:var(--f-base);line-height:1.2}
  .entrada{display:flex;gap:6px;padding:4px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo)}
  .entrada input{min-width:0;width:100%;padding:6px;border:0;background:transparent;color:var(--txt);font:var(--f-sec) var(--sans)}.entrada input::placeholder{color:var(--txt2);opacity:1}
  .entrada button{display:grid;place-items:center;flex:none;min-width:2.75rem;min-height:2.75rem;border-radius:8px;background:var(--pri);color:var(--sobre-pri)}.entrada button:disabled{background:var(--panel-2);color:var(--txt2);cursor:default}
  .oculto .orbe{width:3.25rem;height:3.25rem}
  [data-estado='leyendo'] .orbe,[data-estado='pensando'] .orbe,[data-estado='comprobando'] .orbe,[data-estado='ejecutando'] .orbe{border-color:var(--pri-t)}
  [data-estado='esperando'] .orbe{border-color:var(--atn)}[data-estado='listo'] .orbe{border-color:var(--ok)}[data-estado='error'] .orbe{border-color:var(--rojo)}
  .estado{font-size:var(--f-sec);overflow-wrap:anywhere;text-align:left;line-height:1.35;color:var(--txt2)}
  .oculto{font-size:var(--f-sec)}
  .globo{position:fixed;left:50%;bottom:var(--borde-barra-inferior,84px);transform:translateX(-50%);z-index:55;width:min(48rem,calc(100vw - 24px));max-height:calc(100dvh - var(--borde-barra-superior,80px) - var(--borde-barra-inferior,84px));color:var(--txt)}
  .reaccion{padding:12px;background:var(--panel);border:1px solid var(--linea2);border-radius:var(--r-panel);box-shadow:var(--sombra-panel);font-size:var(--f-sec)}.reaccion p{margin:0 0 8px;overflow-wrap:anywhere}.reaccion button{margin-right:8px;padding:6px;border:1px solid var(--linea2);border-radius:var(--r-control)}
  button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
  input:focus-visible{outline:2px solid var(--focus-line);outline-offset:1px;border-radius:6px}
</style>
