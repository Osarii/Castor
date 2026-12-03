<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { cargarTareas, irPestana } from '$lib/estado';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
  import Icono from '$lib/ui/Icono.svelte';
  let { objetivo }: { objetivo: ObjetivoPersistente } = $props();
  let ocupado = $state(false), error = $state('');
  const fase = $derived(objetivo.tareas.find((t) => t.estado === 'esperando_aprobacion' || (t.estado === 'pendiente' && t.revision_manual && t.intentos === 0)));
  async function continuar() {
    if (!fase || ocupado) return;
    if (objetivo.politica.permisos !== 'completo' && !window.confirm('Esta fase usará cuota de los agentes. ¿Continuar?')) return;
    ocupado = true; error = '';
    try { await servicioObjetivos.aprobarTarea(objetivo.id, fase.id, 'boton:TarjetaAprobacion'); await cargarTareas(true); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; }
  }
</script>
<section class="aprobacion" aria-label="Aprobación necesaria">
  <h3><Icono nombre="escudo" />Esperando tu decisión</h3>
  <p>Fase {objetivo.tareas.indexOf(fase!) + 1}{fase?.criterio ? ` · ${fase.criterio}` : ''}. Al continuar se inician agentes{fase?.agentes?.length ? ` (${fase.agentes.join(', ')})` : ''} y se gasta cuota.</p>
  {#if error}<p transition:suave|global role="alert">{error}</p>{/if}
  <div class="acciones">
    <button class="b primario" disabled={ocupado || !fase} onclick={() => void continuar()}><Icono nombre="play" />{ocupado ? 'Continuando…' : `Continuar fase ${objetivo.tareas.indexOf(fase!) + 1}`}</button>
    <button class="b" onclick={() => irPestana('diff')}><Icono nombre="ordenar" />Revisar cambios</button>
  </div>
</section>

<style>
  .aprobacion{padding:12px;border:1px solid color-mix(in srgb,var(--atn) 45%,transparent);border-radius:var(--r-panel);background:var(--atnf);overflow-wrap:anywhere}
  h3{display:flex;align-items:center;gap:8px;margin:0 0 4px;color:var(--atn);font-size:var(--f-base)}
  .aprobacion p{margin:0;color:var(--txt);font-size:var(--f-sec)}
  .acciones{display:flex;gap:8px;flex-wrap:wrap;margin-top:12px}
</style>
