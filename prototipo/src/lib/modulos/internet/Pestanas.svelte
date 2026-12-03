<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import type { PaginaInternet } from './servicio';
  let { tabs, ocupado, limite, puedeCrear, puedeCerrar = true, alAbrir, alCerrar, alCrear }: {
    tabs: PaginaInternet['tabs']; ocupado: boolean; limite: number; puedeCrear: boolean; puedeCerrar?: boolean;
    alAbrir: (id: string) => void; alCerrar: (id: string) => void; alCrear: () => void;
  } = $props();
  let compacta = $state(false);
</script>

<nav class="pestanas" class:compacta aria-label="Pestañas del navegador">
  <button class="alternar" aria-label={compacta ? 'Expandir pestañas' : 'Contraer pestañas'} aria-expanded={!compacta} title={compacta ? 'Expandir pestañas' : 'Contraer pestañas'} onclick={() => compacta = !compacta}>
    <Icono nombre="panel" /><span class="etiqueta">Pestañas</span>
  </button>
  <div class="lista">
    {#each tabs as tab (tab.id)}
      <div class="pestana" class:activa={tab.active}>
        <button class="abrir" aria-label="Abrir pestaña {tab.title || tab.url}" title={tab.title || tab.url} aria-current={tab.active ? 'page' : undefined} disabled={ocupado} onclick={() => alAbrir(tab.id)}>
          <Icono nombre="globo" /><span class="etiqueta">{tab.title || tab.url}</span>
        </button>
        <button class="cerrar" aria-label="Cerrar pestaña {tab.title || tab.url}" title="Cerrar pestaña" disabled={ocupado || !puedeCerrar} onclick={() => alCerrar(tab.id)}><Icono nombre="cerrar" /></button>
      </div>
    {/each}
  </div>
  <button class="crear" aria-label="Duplicar pestaña actual" title="Duplicar pestaña actual" disabled={ocupado || !puedeCrear || tabs.length >= limite} onclick={alCrear}><Icono nombre="mas" /><span class="etiqueta">Duplicar pestaña</span></button>
</nav>

<style>
  .pestanas { display:flex; flex-direction:column; width:12rem; max-width:32cqw; min-width:0; gap:8px; padding:6px; color:var(--txt2); }
  .pestanas button { display:flex; align-items:center; gap:8px; min-height:36px; padding:8px; border:0; background:transparent; color:inherit; border-radius:var(--r-control); min-width:0; font-size:var(--f-sec); }
  button:hover:not(:disabled) { background:var(--hover); color:var(--txt); }
  button:disabled { opacity:.45; cursor:default; }
  .etiqueta { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .lista { display:flex; flex-direction:column; gap:4px; min-height:0; overflow:auto; flex:1; padding:2px; }
  .pestana { display:flex; flex:none; min-width:0; border-radius:var(--r-control); }
  .activa { background:var(--sel); color:var(--txt); }
  .activa .abrir { font-weight:650; }
  .abrir { flex:1; }
  .pestanas .cerrar { padding:6px; width:28px; flex:none; justify-content:center; }
  .cerrar :global(.ic) { width:14px; height:14px; }
  .compacta { width:3.25rem; max-width:none; }
  .compacta .etiqueta { display:none; }
  .compacta .pestana { flex-wrap:wrap; }
  .compacta .abrir, .compacta .cerrar { justify-content:center; width:100%; }
  .compacta .cerrar { min-height:28px; }
  @media(pointer:coarse) {
    .pestanas button, .compacta .cerrar { min-height:44px; }
    .pestanas .cerrar { width:44px; }
    .pestanas.compacta { width:3.75rem; }
    .compacta .cerrar { width:100%; }
  }
</style>
