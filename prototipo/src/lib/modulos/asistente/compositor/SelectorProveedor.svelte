<script lang="ts">
  import { onDestroy } from 'svelte';
  import { enEscritorio, informar } from '$lib/shell/escritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import type { Proveedor } from '../modelo';
  import type { OpcionCuenta } from '../cuentasConversar';
  import { etiquetaCortaProveedor, etiquetaProveedor } from './compositorModelo';

  let {
    proveedores,
    proveedor,
    version = '',
    nombreCuenta = '',
    cargarCuentas,
    alElegirCuenta,
    comprobando = false,
    deshabilitado = false,
    alElegir,
    alComprobar,
  }: {
    proveedores: readonly Proveedor[];
    proveedor: Proveedor | '';
    version?: string;
    nombreCuenta?: string;
    cargarCuentas?: () => Promise<OpcionCuenta[]>;
    alElegirCuenta?: (id: string) => void;
    comprobando?: boolean;
    deshabilitado?: boolean;
    alElegir: (proveedor: Proveedor) => void;
    alComprobar: () => void;
  } = $props();

  let menuAnterior: { close: () => Promise<void> } | undefined;
  const etiqueta = $derived(etiquetaCortaProveedor(proveedor, proveedores, comprobando, nombreCuenta));
  const detalleVersion = $derived(proveedor && version ? etiquetaProveedor(proveedor, version) : undefined);
  const bloqueado = $derived(deshabilitado || comprobando);

  onDestroy(() => {
    void menuAnterior?.close();
    menuAnterior = undefined;
  });

  async function abrirMenu(evento: MouseEvent) {
    if (bloqueado || !proveedores.length) return;
    const boton = evento.currentTarget as HTMLElement | null;
    const rect = boton?.getBoundingClientRect();
    try {
      const [{ Menu }, { LogicalPosition }] = await Promise.all([
        import('@tauri-apps/api/menu'),
        import('@tauri-apps/api/dpi'),
      ]);
      const cuentas = alElegirCuenta && cargarCuentas ? await cargarCuentas().catch(() => []) : [];
      await menuAnterior?.close();
      menuAnterior = undefined;
      const menu = await Menu.new({
        items: [...proveedores.map(item => ({
          id: `proveedor:${item}`,
          text: etiquetaProveedor(item, version),
          checked: item === proveedor,
          action: () => alElegir(item),
        })),
        ...(cuentas.length > 1 ? [
          { item: 'Separator' as const },
          ...cuentas.map(cuenta => ({
            id: `cuenta:${cuenta.id}`,
            text: `Cuenta «${cuenta.nombre}»`,
            checked: cuenta.enUso,
            action: () => alElegirCuenta?.(cuenta.id),
          })),
        ] : [])],
      });
      menuAnterior = menu;
      const posicion = rect ? new LogicalPosition(rect.left, rect.bottom) : undefined;
      await menu.popup(posicion);
    } catch (error) {
      informar(error);
    }
  }
</script>

{#if !proveedores.length}
  <button
    type="button"
    class="selector-proveedor sin-sesion"
    disabled={bloqueado}
    onclick={alComprobar}
  >
    <span class="texto-selector">{etiqueta}</span>
  </button>
{:else if enEscritorio}
  <button
    type="button"
    class="selector-proveedor"
    aria-label="Herramienta de IA"
    aria-haspopup="menu"
    title={detalleVersion}
    disabled={bloqueado}
    onclick={abrirMenu}
  >
    <span class="texto-selector">{etiqueta}</span>
    <Icono nombre="abajo" tamano={12} />
  </button>
{:else}
  <select
    class="selector-select"
    aria-label="Herramienta de IA"
    title={detalleVersion}
    value={proveedor}
    disabled={bloqueado}
    onchange={evento => {
      const elegido = evento.currentTarget.value as Proveedor;
      if (elegido) alElegir(elegido);
    }}
  >
    {#each proveedores as item (item)}
      <option value={item}>{etiquetaCortaProveedor(item, proveedores, false, nombreCuenta)}</option>
    {/each}
  </select>
{/if}

<style>
  .selector-proveedor,
  .selector-select {
    display: inline-flex;
    align-items: center;
    min-height: 28px;
    padding: 0 10px;
    border: 0;
    border-radius: 999px;
    background: transparent !important;
    font: 500 13px/1.2 var(--sans);
    color: var(--txt2);
    max-width: 100%;
    cursor: pointer;
  }

  .selector-proveedor {
    gap: 5px;
  }

  .selector-proveedor:hover:not(:disabled),
  .selector-select:hover:not(:disabled) {
    background: var(--hoy-suave-hover) !important;
    color: var(--txt);
  }

  .selector-proveedor:focus-visible,
  .selector-select:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }

  .selector-proveedor.sin-sesion {
    color: var(--txt3);
  }

  .selector-proveedor:disabled,
  .selector-select:disabled {
    opacity: 0.6;
    cursor: default;
  }

  .texto-selector {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .selector-select {
    appearance: auto;
    padding-inline-end: 8px;
  }
</style>
