<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import { abrirPanel } from './escritorio.svelte';
  import { cargadoresPaneles } from '$lib/modulos/registro';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import { ultimasCuotas } from '$lib/modulos/cuotas/estado';
  import { fechaLectura, nombres, ventanas, type Proveedor } from '$lib/modulos/cuotas/modelo';
  const proveedores: Proveedor[] = ['codex', 'claude', 'agy'];
  import Portal from '$lib/ui/Portal.svelte';

  let abierto = $state(false);
  let { visible = true }: { visible?: boolean } = $props();
  $effect(() => { if (!visible) abierto = false; });
  function cerrar() { abierto = false; }
</script>

<button class="isla" title="Ver cuotas por cuenta y reinicios" aria-haspopup="dialog" aria-expanded={abierto} onclick={() => abierto = true}>
  <span class="titulo-isla">IA</span>
  {#each proveedores as proveedor}
    {@const lectura = $ultimasCuotas[proveedor]}
    {@const sesion = ventanas(lectura)[0]}
    {@const valor = sesion.usado}
    <span class="resumen" title={`${nombres[proveedor]} · Sesión: ${valor == null ? sesion.motivo : `${Math.round(valor)} % usado`} · cuenta ${lectura?.cuenta ?? '—'} · Recibido: ${fechaLectura(lectura)}`}>
      <span class="marca"><IconoIa proveedor={proveedor === 'agy' ? 'antigravity-gemini' : proveedor} tamano={16} /></span>
      <span class="proveedor">{nombres[proveedor]}</span>
      <strong aria-label={valor == null ? 'Sin dato' : `${valor}% usado`}>{valor == null ? '—' : `${Math.round(valor)}%`}</strong>
      <span class="anillo" class:sin-dato={valor == null} style={`--uso:${valor ?? 0}%`} aria-hidden="true"></span>
    </span>
  {/each}
</button>

{#if abierto}
  <Portal>
    <button class="fuera" data-superficie-cierre aria-label="Cerrar uso de IA" tabindex="-1" onclick={cerrar}></button>
    <div class="detalle" transition:suave|global role="dialog" aria-label="Uso de IA" aria-modal="true" tabindex="-1" use:focoDialogo={cerrar}>
      <header>
        <h2>Uso de IA</h2>
        <button class="b" onclick={() => { cerrar(); abrirPanel('cuotas'); }}>Abrir panel</button>
        <button class="b" onclick={cerrar}>Cerrar</button>
      </header>
      {#await cargadoresPaneles.cuotas()}
        <p role="status">Abriendo cuotas…</p>
      {:then modulo}
        <modulo.default />
      {:catch}
        <p role="alert">No se pudieron abrir las cuotas. Cierra y vuelve a abrir Uso de IA para reintentar.</p>
      {/await}
    </div>
  </Portal>
{/if}

<style>
  .isla{display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:6px;min-width:0;max-width:100%;min-height:2.75rem;padding:8px;border:1px solid var(--linea2);border-radius:var(--r-capsula);background:var(--panel);color:var(--txt);font-size:var(--f-sec)}
  .isla:hover,.isla:focus-visible{background:var(--hover)}
  .titulo-isla{font-size:.6875rem;font-weight:800;color:var(--txt2);padding:0 3px}
  .resumen{display:flex;align-items:center;flex-wrap:wrap;justify-content:center;gap:4px;min-width:0;max-width:100%;padding:3px 5px;font-variant-numeric:tabular-nums}
  .proveedor{overflow-wrap:anywhere;font-size:.75rem}
  .marca{display:grid;place-items:center;width:19px;height:19px;flex:none;border-radius:6px;background:var(--panel-2)}
  .anillo{width:15px;height:15px;flex:none;border-radius:50%;background:conic-gradient(var(--pri-t) var(--uso),var(--linea2) 0);mask:radial-gradient(farthest-side,transparent 54%,#000 59%)}
  .anillo.sin-dato{background:var(--linea2)}
  .fuera{position:fixed;inset:0;width:100%;height:100%;cursor:default;background:transparent}
  .detalle{position:fixed;bottom:var(--borde-barra-inferior,72px);left:50%;transform:translateX(-50%);width:min(38rem,calc(100vw - 24px));max-height:calc(100dvh - var(--borde-barra-superior,72px) - var(--borde-barra-inferior,72px));overflow:auto;padding:12px;border:1px solid var(--linea2);border-radius:16px;background:var(--panel);color:var(--txt);box-shadow:var(--sombra-menu);font-size:var(--f-sec)}
  header{display:flex;align-items:center;gap:10px;flex-wrap:wrap;margin-bottom:14px}h2{margin:0;font-size:1.125rem;flex:1}
  .detalle{transform-origin:bottom center;backdrop-filter:none;-webkit-backdrop-filter:none}
  .detalle :global(.panel-cuotas){padding:0;border:0;background:transparent;backdrop-filter:none;-webkit-backdrop-filter:none}
  button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
</style>
