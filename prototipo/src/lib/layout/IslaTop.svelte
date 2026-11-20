<script lang="ts">
  import { Tooltip } from 'bits-ui';
  import { nav, tema, cambiarTema, alternarMenuMovil, abrirReportarBugs } from '$lib/estado';
  import { tituloDe } from '$lib/modulos/registro';
  import Icono from '$lib/ui/Icono.svelte';
  const textoTema = $derived(tema.actual === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro');
</script>

<Tooltip.Provider delayDuration={400}>
  <div class="isla-top isla">
    <button
      type="button"
      class="btn-ic btn-menu"
      aria-label={nav.menuMovil ? 'Cerrar menú' : 'Abrir menú'}
      aria-expanded={nav.menuMovil}
      onclick={alternarMenuMovil}
    >
      <Icono nombre={nav.menuMovil ? 'cerrar' : 'menu'} />
    </button>
    <span class="miga">{tituloDe(nav.pantalla)}</span>
    <button type="button" class="btn-bugs" aria-current={nav.pantalla === 'escucha' ? 'page' : undefined} onclick={abrirReportarBugs}>
      <Icono nombre="alerta" />Reportar bugs
    </button>
    <Tooltip.Root>
      <Tooltip.Trigger class="btn-ic" aria-label="Buscar"><Icono nombre="buscar" /></Tooltip.Trigger>
      <Tooltip.Content class="burbuja" sideOffset={8}>Buscar <kbd>⌘K</kbd></Tooltip.Content>
    </Tooltip.Root>
    <Tooltip.Root>
      <Tooltip.Trigger class="btn-ic" aria-label={textoTema} onclick={(e: MouseEvent) => cambiarTema(e.currentTarget as HTMLElement)}>
        <span class="tema-ic"><Icono nombre="sol" clase="i-sol" /><Icono nombre="luna" clase="i-luna" /></span>
      </Tooltip.Trigger>
      <Tooltip.Content class="burbuja" sideOffset={8}>{textoTema}</Tooltip.Content>
    </Tooltip.Root>
  </div>
</Tooltip.Provider>

<style>
  .isla-top { position: fixed; top: 10px; right: 10px; z-index: 15; display: flex; align-items: center; gap: 2px; padding: 4px; border-radius: 13px; }
  .btn-menu { display: none; }
  @media (max-width: 720px) {
    .btn-menu { display: grid; width: 40px; height: 40px; }
  }
  .btn-bugs { display: inline-flex; align-items: center; gap: 6px; height: 34px; padding: 0 12px; border-radius: 10px; font: 600 12.5px var(--sans); color: var(--tx-2); transition: background-color 0.2s, color 0.2s; }
  .btn-bugs:hover, .btn-bugs[aria-current='page'] { background: var(--hover); color: var(--tx); }
  .btn-bugs :global(.ic) { width: 16px; height: 16px; }
  @media (max-width: 720px) { .btn-bugs { padding: 0 8px; } }
  .miga { padding: 0 10px 0 8px; font-weight: 600; }
  .tema-ic { position: relative; width: 17px; height: 17px; display: block; }
  .tema-ic :global(.ic) { position: absolute; inset: 0; transition: transform 0.55s var(--e-res), opacity 0.3s; }
  :global([data-theme='dark']) .tema-ic :global(.i-luna),
  :global([data-theme='light']) .tema-ic :global(.i-sol) { transform: rotate(-120deg) scale(0.3); opacity: 0; }
  :global(.burbuja) {
    z-index: 50; background: var(--tx); color: var(--bg); font-size: 12px; font-weight: 500; padding: 5px 9px; border-radius: 8px;
    box-shadow: 0 8px 20px -8px rgba(0, 0, 0, 0.4); animation: entra 0.15s var(--e-out);
  }
  :global(.burbuja kbd) { font: 500 11px var(--mono); opacity: 0.7; margin-left: 4px; }
</style>
