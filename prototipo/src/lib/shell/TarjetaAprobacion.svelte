<script lang="ts">
  import { cargarTareas, irPestana, nav } from '$lib/estado';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
  import Icono from '$lib/ui/Icono.svelte';
  let { objetivo }: { objetivo: ObjetivoPersistente } = $props();
  let ocupado = $state(false), error = $state('');
  const fase = $derived(objetivo.tareas.find((t) => t.estado === 'esperando_aprobacion' || (t.estado === 'pendiente' && t.revision_manual && t.intentos === 0)));
  async function continuar() {
    if (!fase || ocupado) return;
    ocupado = true; error = '';
    try { await servicioObjetivos.aprobarTarea(objetivo.id, fase.id); await cargarTareas(); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; }
  }
</script>
<section class="aprobacion" aria-label="Aprobación necesaria"><h3><Icono nombre="escudo" />Esperando tu decisión</h3><p>Continuar con la fase {objetivo.tareas.indexOf(fase!) + 1} «{fase?.id}» iniciará agentes y gastará cuota.</p>{#if error}<p role="alert">{error}</p>{/if}<div><button class="primario" disabled={ocupado || !fase} onclick={() => void continuar()}><Icono nombre="play" />{ocupado ? 'Continuando…' : `Continuar fase ${objetivo.tareas.indexOf(fase!) + 1}`}</button><button onclick={() => irPestana('diff')}><Icono nombre="ordenar" />Revisar cambios</button><button onclick={() => irPestana('chat')}><Icono nombre="chat" />Pedir ajustes</button></div></section>
<style>.aprobacion{margin:4px 0 4px 38px;padding:14px;border:1px solid color-mix(in srgb,var(--atn) 55%,transparent);border-radius:12px;background:var(--atnf)}h3{display:flex;align-items:center;gap:8px;margin:0 0 5px;color:var(--atn);font-size:14px}.aprobacion p{margin:0;color:var(--txt2)}.aprobacion>div{display:flex;gap:8px;flex-wrap:wrap;margin-top:12px}.aprobacion button{display:inline-flex;align-items:center;gap:7px;min-height:36px;padding:6px 11px;border:1px solid var(--linea2);border-radius:8px;color:var(--txt2)}.aprobacion .primario{background:var(--pri);color:var(--sobre-pri);border-color:var(--pri);font-weight:700}.aprobacion button:disabled{opacity:.6}</style>
