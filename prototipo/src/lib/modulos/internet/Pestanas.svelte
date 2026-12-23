<script lang="ts">
  import { segmentado } from '$lib/ui/movimiento';
  import { navegarPestanas } from '$lib/ui/listaEscritorio';
  import Icono from '$lib/ui/Icono.svelte';
  import type { PaginaInternet } from './servicio';
  let { tabs, ocupado, limite, puedeCrear, puedeCerrar = true, discreta = false, alAbrir, alCerrar, alCrear }: {
    tabs: PaginaInternet['tabs']; ocupado: boolean; limite: number; puedeCrear: boolean; puedeCerrar?: boolean; discreta?: boolean;
    alAbrir: (id: string) => void; alCerrar: (id: string) => void; alCrear: () => void;
  } = $props();
  let compacta = $state(false);
</script>

<nav class="pestanas" class:compacta class:discreta aria-label="Pestañas del navegador">
  <button class="alternar" aria-label={compacta ? 'Expandir pestañas' : 'Contraer pestañas'} aria-expanded={!compacta} title={compacta ? 'Expandir pestañas' : 'Contraer pestañas'} onclick={() => compacta = !compacta}>
    <Icono nombre="panel" /><span class="etiqueta">Pestañas</span>
  </button>
  <div class="lista" use:navegarPestanas use:segmentado={{ valor: tabs.find(tab => tab.active)?.id, subrayado: !discreta }}>
    {#each tabs as tab (tab.id)}
      <div class="pestana" class:activa={tab.active}>
        <button class="abrir" data-fila data-medicion="Cambiar de pestaña del navegador" aria-pressed={!!tab.active} aria-label="Abrir pestaña {tab.title || tab.url}" title={tab.title || tab.url} aria-current={tab.active ? 'page' : undefined} disabled={ocupado} onclick={() => alAbrir(tab.id)}>
          <Icono nombre="globo" /><span class="etiqueta">{tab.title || tab.url}</span>
        </button>
        <button class="cerrar" aria-label="Cerrar pestaña {tab.title || tab.url}" title="Cerrar pestaña" disabled={ocupado || !puedeCerrar} onclick={() => alCerrar(tab.id)}><Icono nombre="cerrar" /></button>
      </div>
    {/each}
  </div>
  <button class="crear" aria-label="Duplicar pestaña actual" title="Duplicar pestaña actual" disabled={ocupado || !puedeCrear || tabs.length >= limite} onclick={alCrear}><Icono nombre="mas" /><span class="etiqueta">Duplicar pestaña</span></button>
</nav>

<style>
  .pestanas { display:flex; align-items:center; flex:none; min-width:0; gap:4px; padding:0 6px; color:var(--txt2); background:var(--panel-2); border-bottom:1px solid var(--linea); }
  .pestanas button { display:flex; align-items:center; gap:6px; height:32px; padding:0 6px; border:0; background:transparent; color:inherit; min-width:0; font-size:calc(13px * var(--escala-texto,1)); }
  button:hover:not(:disabled) { color:var(--txt); }
  button:disabled { opacity:.45; cursor:default; }
  .etiqueta { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .lista { display:flex; gap:4px; min-width:0; overflow:auto; flex:1; }
  .pestana { display:flex; flex:none; max-width:min(192px, 52cqw); min-width:0; }
  .activa .abrir { color:var(--txt); font-weight:550; box-shadow:inset 0 -2px var(--atn); }
  .lista:global([data-pastilla]) .activa .abrir { box-shadow:none; }
  .pestanas .cerrar { width:28px; flex:none; justify-content:center; }
  .cerrar :global(.ic) { width:14px; height:14px; }
  .alternar, .crear { flex:none; }
  .compacta .etiqueta, .alternar .etiqueta, .crear .etiqueta { display:none; }
  .discreta { background:transparent; border:0; }
  .discreta .pestana { max-width:220px; }
  .discreta .etiqueta { white-space:normal; overflow-wrap:anywhere; text-overflow:clip; text-align:start; }
  .discreta button { height:auto; min-height:32px; }
  .discreta .activa .abrir { background:var(--hoy-fila); border-radius:8px; box-shadow:none; }
  @media(pointer:coarse) { .pestanas button { min-height:44px; } }
</style>
