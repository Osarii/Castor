<script lang="ts">
  import { onDestroy } from 'svelte';
  import { proyectos, chats, nav } from '$lib/estado';
  import { terminalesUI, solicitar } from './estado.svelte';
  import { MAX_TERMINALES, gestoHumano } from './modelo';
  import TerminalSesion from './TerminalSesion.svelte';
  let { visible = true }: { visible?: boolean } = $props();
  let proyectoId = $state(nav.proyecto ?? '');
  let seleccionada = $state('');
  let error = $state('');
  const disponibles = $derived(proyectos.lista.filter(p => p.repo || chats.contextos[p.id]?.repo));
  $effect(() => { const ultima = terminalesUI.solicitudes.at(-1); if (ultima) seleccionada = ultima.clave; });
  function nueva(e: Event) {
    if (!gestoHumano(e)) return;
    const p = proyectos.lista.find(p => p.id === proyectoId);
    const repo = p?.repo || chats.contextos[proyectoId]?.repo;
    if (!repo) { error = 'Selecciona un proyecto con carpeta local.'; return; }
    try { solicitar({ repo }); error = ''; } catch (e) { error = String(e); }
  }
  function quitar(clave: string) {
    terminalesUI.solicitudes = terminalesUI.solicitudes.filter(s => s.clave !== clave);
    if (seleccionada === clave) seleccionada = terminalesUI.solicitudes.at(-1)?.clave ?? '';
  }
  onDestroy(() => { terminalesUI.solicitudes = []; });
</script>
<section class="terminal-panel" aria-label="Terminales integradas">
  <div class="acciones"><label>Proyecto<select bind:value={proyectoId}><option value="">Selecciona un proyecto</option>{#each disponibles as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}</select></label><button class="b" disabled={terminalesUI.solicitudes.length >= MAX_TERMINALES} onclick={nueva}>Nueva terminal ({terminalesUI.solicitudes.length}/4)</button></div>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if !terminalesUI.solicitudes.length}<p>Abre una terminal del proyecto o usa «Abrir terminal» en una cuenta de Ajustes. Cerrar una sesión termina sus procesos; la salida no se guarda.</p>{/if}
  <div class="pestanas" aria-label="Sesiones">{#each terminalesUI.solicitudes as s, i (s.clave)}<div><button class="b" aria-pressed={seleccionada === s.clave} onclick={() => seleccionada = s.clave}>{s.proveedor ? `${s.proveedor === 'codex' ? 'Codex' : 'Claude'} · ${s.nombreCuenta}` : `Proyecto · ${i + 1}`}</button><button class="b" aria-label={`Cerrar terminal ${i + 1} y sus procesos`} onclick={() => quitar(s.clave)}>×</button></div>{/each}</div>
  <div class="contenido">{#each terminalesUI.solicitudes as solicitud (solicitud.clave)}<TerminalSesion {solicitud} visible={visible && seleccionada === solicitud.clave} />{/each}</div>
</section>
<style>
  .terminal-panel{display:flex;flex-direction:column;height:100%;min-height:0;gap:8px}.acciones{display:flex;flex-wrap:wrap;align-items:end;gap:8px}label{display:grid;gap:4px;font-size:var(--f-sec)}select{max-width:100%;color:var(--txt);background:var(--campo);border:1px solid var(--linea);padding:8px;border-radius:var(--r-control)}p{font-size:var(--f-sec);color:var(--txt2)}.pestanas{display:flex;gap:6px;overflow:auto;flex:none}.pestanas>div{display:flex;flex:none}.pestanas [aria-pressed=true]{background:var(--sel);box-shadow:inset 0 -2px var(--pri)}.contenido{flex:1;min-height:0}
</style>
