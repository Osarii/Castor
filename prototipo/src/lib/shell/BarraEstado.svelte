<script lang="ts">
  import { cambiarTema, tema, tareasVisibles } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  const tareas = $derived(tareasVisibles());
  const trabajando = $derived(tareas.filter((t) => t.estado === 'trabajando').length);
</script>
<footer class="estado" data-recorrido="estado"><span><Icono nombre="wifi" />Servidor local</span><span><Icono nombre="girando" />{trabajando} trabajando</span><span class="sp"></span><button onclick={(e) => cambiarTema(e.currentTarget)} aria-label="Cambiar tema"><Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />Tema</button><span>v0.1.0</span></footer>
<style>.estado{display:flex;align-items:center;gap:12px;padding:0 12px;background:color-mix(in srgb,var(--riel) 94%,var(--escritorio));align-items:center;backdrop-filter:var(--blur);-webkit-backdrop-filter:var(--blur);border:1px solid var(--linea2);border-radius:12px;font: 0.6875rem var(--mono);color:var(--txt2)}.estado span,.estado button{display:flex;align-items:center;gap:6px}.estado :global(.ic){width:14px;height:14px}.sp{margin-left:auto}.estado button{min-height:24px;padding:0 6px;border-radius:6px;color:var(--txt2);cursor:pointer}.estado button:hover{background:var(--hover);color:var(--txt)}@media(max-width:600px){.estado span:nth-child(2){display:none}}</style>
